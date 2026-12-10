//! This module holds functionality specific to using Github's REST API.
//!
//! In the root module, we just implement the RestApiClient trait.
//! In other (private) submodules we implement behavior specific to Github's REST API.

use std::{env, fs::OpenOptions, io::Write, path::PathBuf};

use async_trait::async_trait;
use reqwest::{Client, Method, Url};

use crate::{
    FileAnnotation, OutputVariable, ReviewAction, ReviewOptions, ThreadCommentOptions,
    client::{
        ClientError, RestApiClient, RestApiRateLimitHeaders,
        common::{PullRequestInfo, PullRequestState},
    },
    file_annotations::print_workflow_commands,
};
mod graphql;
mod serde_structs;
use serde_structs::{FullReview, ReviewDiffComment};
mod specific_api;

#[cfg(feature = "file-changes")]
use crate::{FileDiffLines, FileFilter, LinesChangedOnly, parse_diff};
#[cfg(feature = "file-changes")]
use std::{collections::HashMap, path::Path};

/// A structure to work with Github REST API.
pub struct GithubApiClient {
    /// The HTTP request client to be used for all REST API calls.
    client: Client,

    /// The CI run's event payload from the webhook that triggered the workflow.
    pull_request: Option<PullRequestInfo>,

    /// The name of the event that was triggered when running cpp_linter.
    event_name: Option<String>,

    /// The value of the `GITHUB_API_URL` environment variable.
    api_url: Url,

    /// The value of the `GITHUB_GRAPHQL_URL` environment variable.
    graphql_url: Url,

    /// The value of the `GITHUB_REPOSITORY` environment variable.
    repo: String,

    /// The value of the `GITHUB_SHA` environment variable.
    sha: String,

    /// The commit that a pushed branch pointed to before a push event.
    ///
    /// This is [`None`] for any other event, or if a push event has no such commit
    /// (eg. the branch was just created).
    #[cfg(feature = "file-changes")]
    push_base: Option<String>,

    /// The value of the `ACTIONS_STEP_DEBUG` environment variable.
    pub debug_enabled: bool,

    /// The response header names that describe the rate limit status.
    rate_limit_headers: RestApiRateLimitHeaders,
}

fn step_summary_url() -> Option<String> {
    let server_url = env::var("GITHUB_SERVER_URL").ok()?;
    let repo = env::var("GITHUB_REPOSITORY").ok()?;
    let run_id = env::var("GITHUB_RUN_ID").ok()?;
    Some(format!(
        "{}/{repo}/actions/runs/{run_id}",
        server_url.trim_end_matches('/')
    ))
}

// implement the RestApiClient trait for the GithubApiClient
#[async_trait]
impl RestApiClient for GithubApiClient {
    fn client_kind(&self) -> String {
        "github".to_string()
    }

    fn api_url(&self) -> Option<Url> {
        Some(self.api_url.clone())
    }

    fn token_env_vars(&self) -> &'static [&'static str] {
        &["GITHUB_TOKEN"]
    }

    fn default_headers(&self) -> Result<reqwest::header::HeaderMap, ClientError> {
        Self::make_headers(false)
    }

    /// This prints a line to indicate the beginning of a related group of [`log`] statements.
    ///
    /// For apps' [`log`] implementations, this function's [`log::info`] output needs to have
    /// no prefixed data.
    /// Such behavior can be identified by the log target `"CI_LOG_GROUPING"`.
    ///
    /// ```
    /// # struct MyAppLogger;
    /// impl log::Log for MyAppLogger {
    /// #    fn enabled(&self, metadata: &log::Metadata) -> bool {
    /// #        log::max_level() > metadata.level()
    /// #    }
    ///     fn log(&self, record: &log::Record) {
    ///         if record.target() == "CI_LOG_GROUPING" {
    ///             println!("{}", record.args());
    ///         } else {
    ///             println!(
    ///                 "[{:>5}]{}: {}",
    ///                 record.level().as_str(),
    ///                 record.module_path().unwrap_or_default(),
    ///                 record.args()
    ///             );
    ///         }
    ///     }
    /// #    fn flush(&self) {}
    /// }
    /// ```
    fn start_log_group(&self, name: &str) {
        log::info!(target: "CI_LOG_GROUPING", "::group::{name}");
    }

    /// This prints a line to indicate the ending of a related group of [`log`] statements.
    ///
    /// See also [`GithubApiClient::start_log_group`] about special handling of
    /// the log target `"CI_LOG_GROUPING"`.
    fn end_log_group(&self, _name: &str) {
        log::info!(target: "CI_LOG_GROUPING", "::endgroup::");
    }

    fn event_name(&self) -> Option<String> {
        self.event_name.clone()
    }

    fn workspace_root(&self) -> Result<Option<PathBuf>, ClientError> {
        env::var("GITHUB_WORKSPACE")
            .map(|v| Some(PathBuf::from(v)))
            .map_err(|e| ClientError::env_var("GITHUB_WORKSPACE", e))
    }

    fn is_debug_enabled(&self) -> bool {
        self.debug_enabled
    }

    fn set_user_agent(&mut self, user_agent: &str) -> Result<(), ClientError> {
        self.client = Client::builder()
            .default_headers(Self::make_headers(true)?)
            .user_agent(user_agent)
            .build()?;
        Ok(())
    }

    async fn post_thread_comment(&self, options: ThreadCommentOptions) -> Result<(), ClientError> {
        env::var("GITHUB_TOKEN").map_err(|e| ClientError::env_var("GITHUB_TOKEN", e))?;
        let comments_url = match &self.pull_request {
            Some(pr_event) => {
                if pr_event.locked {
                    return Ok(()); // cannot comment on locked PRs
                }
                self.api_url.join(
                    format!("repos/{}/issues/{}/comments", self.repo, pr_event.number).as_str(),
                )?
            }
            None => self
                .api_url
                .join(format!("repos/{}/commits/{}/comments", self.repo, self.sha).as_str())?,
        };
        self.update_comment(comments_url, options).await
    }

    #[inline]
    fn is_pr_event(&self) -> bool {
        self.pull_request.is_some()
    }

    #[inline]
    fn is_pr_same_remote(&self) -> bool {
        self.pull_request
            .as_ref()
            .is_some_and(|pr| pr.is_same_remote())
    }

    fn append_step_summary(&self, comment: &str) -> Result<(), ClientError> {
        let gh_out = env::var("GITHUB_STEP_SUMMARY")
            .map_err(|e| ClientError::env_var("GITHUB_STEP_SUMMARY", e))?;
        // step summary MD file can be overwritten/removed in CI runners
        match OpenOptions::new().append(true).open(gh_out) {
            Ok(mut gh_out_file) => {
                writeln!(&mut gh_out_file, "\n{comment}\n")
                    .map_err(|e| ClientError::io("write to GITHUB_STEP_SUMMARY file", e))?;
                if let Some(step_summary_url) = step_summary_url() {
                    log::info!("View step summary at {step_summary_url}");
                }
                Ok(())
            }
            Err(e) => Err(ClientError::io("open GITHUB_STEP_SUMMARY file", e)),
        }
    }

    fn write_output_variables(&self, vars: &[OutputVariable]) -> Result<(), ClientError> {
        if vars.is_empty() {
            // Should probably be an error. This check is only here to prevent needlessly
            // fetching the env var GITHUB_OUTPUT value and opening the referenced file.
            return Ok(());
        }
        let gh_out =
            env::var("GITHUB_OUTPUT").map_err(|e| ClientError::env_var("GITHUB_OUTPUT", e))?;
        match OpenOptions::new().append(true).open(gh_out) {
            Ok(mut gh_out_file) => {
                for out_var in vars {
                    out_var.validate()?;
                    writeln!(&mut gh_out_file, "{out_var}")
                        .map_err(|e| ClientError::io("write to GITHUB_OUTPUT file", e))?;
                }
                Ok(())
            }
            Err(e) => Err(ClientError::io("open GITHUB_OUTPUT file", e)),
        }
    }

    fn write_file_annotations(&self, annotations: &[FileAnnotation]) -> Result<(), ClientError> {
        print_workflow_commands(annotations)
    }

    #[cfg(feature = "file-changes")]
    #[cfg_attr(docsrs, doc(cfg(feature = "file-changes")))]
    async fn get_list_of_changed_files(
        &self,
        file_filter: &FileFilter,
        lines_changed_only: &LinesChangedOnly,
        _base_diff: Option<String>,
        _ignore_index: bool,
    ) -> Result<HashMap<String, FileDiffLines>, ClientError> {
        // A push event can deliver several commits at once.
        if let Some(base) = &self.push_base
            && let Some(files) = self
                .get_pushed_files(base, file_filter, lines_changed_only)
                .await?
        {
            return Ok(files);
        }
        let (url, is_pr) = match &self.pull_request {
            Some(pr_event) => (
                self.api_url.join(
                    format!("repos/{}/pulls/{}/files", self.repo, pr_event.number).as_str(),
                )?,
                true,
            ),
            None => (
                self.api_url
                    .join(format!("repos/{}/commits/{}", self.repo, self.sha).as_str())?,
                false,
            ),
        };
        let mut url = Some(if is_pr {
            Url::parse_with_params(url.as_str(), &[("page", "1")])?
        } else {
            Url::parse_with_params(url.as_str(), &[("page", "1"), ("per_page", "100")])?
        });
        let mut files: HashMap<String, FileDiffLines> = HashMap::new();
        let mut received_files = 0;
        while let Some(endpoint) = url.take() {
            let request = self.make_api_request(&self.client, endpoint, Method::GET, None, None)?;
            let response = self
                .send_api_request(&self.client, request, &self.rate_limit_headers)
                .await
                .map_err(|e| e.add_request_context("get list of changed files"))?;
            url = self.try_next_page(response.headers());
            if let Err(e) = response.error_for_status_ref() {
                if let Ok(body) = response.text().await {
                    log::error!("Failed to get list of changed files: {e:?}\n{body}");
                }
                return Err(
                    ClientError::Request(e).add_request_context("get list of changed files")
                );
            }
            let body = response.text().await?;
            let files_list = if !is_pr {
                let json_value: serde_structs::PushEventFiles = serde_json::from_str(&body)
                    .map_err(|e| ClientError::json("deserialize list of changed files", e))?;
                json_value.files
            } else {
                serde_json::from_str::<Vec<serde_structs::GithubChangedFile>>(&body)
                    .map_err(|e| ClientError::json("deserialize list of changed files", e))?
            };
            received_files += files_list.len();
            Self::collect_changed_files(files_list, file_filter, lines_changed_only, &mut files)?;
        }

        if !is_pr && received_files >= Self::COMMIT_FILES_LIMIT {
            log::warn!(
                "GitHub lists at most {} changed files for a commit. \
                Some files changed by this push may be missing.",
                Self::COMMIT_FILES_LIMIT
            );
        }

        Ok(files)
    }

    async fn cull_pr_reviews(&mut self, options: &mut ReviewOptions) -> Result<(), ClientError> {
        if let Some(pr_info) = self.pull_request.as_ref() {
            if (!options.allow_draft && pr_info.draft)
                || pr_info.locked
                || (!options.allow_closed && pr_info.state == PullRequestState::Closed)
            {
                return Ok(());
            }
            env::var("GITHUB_TOKEN").map_err(|e| ClientError::env_var("GITHUB_TOKEN", e))?;

            // Check existing comments to see if we can reuse any of them.
            // This also removes duplicate comments (if any) from the `options.comments`.
            let keep_reviews = self.check_reused_comments(options).await?;
            // Next hide/resolve any previous reviews that are completely outdated.
            let url = self
                .api_url
                .join(format!("repos/{}/pulls/{}/reviews", self.repo, pr_info.number).as_str())?;
            self.hide_outdated_reviews(url, keep_reviews, &options.marker)
                .await?;
        }
        Ok(())
    }

    async fn post_pr_review(&mut self, options: &ReviewOptions) -> Result<(), ClientError> {
        if let Some(pr_info) = self.pull_request.as_ref() {
            if (!options.allow_draft && pr_info.draft)
                || (!options.allow_closed && pr_info.state == PullRequestState::Closed)
                || pr_info.locked
            {
                return Ok(());
            }
            env::var("GITHUB_TOKEN").map_err(|e| ClientError::env_var("GITHUB_TOKEN", e))?;
            let url = self
                .api_url
                .join(format!("repos/{}/pulls/{}/reviews", self.repo, pr_info.number).as_str())?;
            let payload = FullReview {
                event: match options.action {
                    ReviewAction::Comment => String::from("COMMENT"),
                    ReviewAction::Approve => String::from("APPROVE"),
                    ReviewAction::RequestChanges => String::from("REQUEST_CHANGES"),
                },
                body: if options.summary.starts_with(&options.marker) {
                    options.summary.clone()
                } else {
                    format!("{}{}", options.marker, options.summary)
                },
                comments: options
                    .comments
                    .iter()
                    .map(ReviewDiffComment::from)
                    .map(|mut r| {
                        if !r.body.starts_with(&options.marker) {
                            r.body = format!("{}{}", options.marker, r.body);
                        }
                        r
                    })
                    .collect(),
            };
            let request = self.make_api_request(
                &self.client,
                url,
                Method::POST,
                Some(
                    serde_json::to_string(&payload)
                        .map_err(|e| ClientError::json("serialize PR review payload", e))?,
                ),
                None,
            )?;
            let response = self
                .send_api_request(&self.client, request, &self.rate_limit_headers)
                .await;
            match response {
                Ok(response) => {
                    self.log_response(response, "Failed to post PR review")
                        .await;
                }
                Err(e) => {
                    return Err(e.add_request_context("post PR review"));
                }
            }
        }
        Ok(())
    }
}

#[cfg(feature = "file-changes")]
impl GithubApiClient {
    /// The most files that GitHub lists when comparing 2 commits.
    const COMPARE_FILES_LIMIT: usize = 300;
    /// The most files that GitHub lists for a commit.
    const COMMIT_FILES_LIMIT: usize = 3000;

    /// Add the qualifying `files_list` (from a REST API response) to `files`.
    fn collect_changed_files(
        files_list: Vec<serde_structs::GithubChangedFile>,
        file_filter: &FileFilter,
        lines_changed_only: &LinesChangedOnly,
        files: &mut HashMap<String, FileDiffLines>,
    ) -> Result<(), ClientError> {
        use serde_structs::GitHubChangedFileStatus;

        for file in files_list {
            let ext = Path::new(&file.filename).extension().unwrap_or_default();
            if !file_filter
                .extensions
                .contains(&ext.to_string_lossy().to_string())
                // skip files that were removed, since there's no content to analyze.
                || matches!(file.status, GitHubChangedFileStatus::Removed)
            {
                continue;
            }
            if let Some(patch) = file.patch {
                let diff = format!(
                    "diff --git a/{old} b/{new}\n--- a/{old}\n+++ b/{new}\n{patch}\n",
                    old = file.previous_filename.unwrap_or(file.filename.clone()),
                    new = file.filename,
                );
                for (name, info) in parse_diff(&diff, file_filter, lines_changed_only)? {
                    files.entry(name).or_insert(info);
                }
            } else if matches!(lines_changed_only, LinesChangedOnly::Off) {
                // file may have been only renamed (or had its mode changed, or is binary).
                // include it because lines are not filtered (eg. for files-changed-only).
                files.entry(file.filename).or_default();
            } else if file.changes == 0 {
                log::debug!(
                    "File {} has no changed lines (eg. renamed, mode change, or binary), skipping",
                    file.filename
                );
            } else {
                log::warn!(
                    "File {} has no patch info about {} changes, skipping",
                    file.filename,
                    file.changes
                );
            }
            // else changes are too big (per git server limits) or we don't care
        }
        Ok(())
    }

    /// Get the files changed by all commits of a push event.
    ///
    /// A push event can deliver several commits at once, so this compares the pushed
    /// commit (`GITHUB_SHA`) with the commit that the branch pointed to before (`base`).
    ///
    /// Returns [`None`] if the commits cannot be compared (eg. `base` no longer exists
    /// after a force push), or if a single-commit comparison reaches GitHub's file limit.
    /// The caller should then only use the pushed commit's changes.
    async fn get_pushed_files(
        &self,
        base: &str,
        file_filter: &FileFilter,
        lines_changed_only: &LinesChangedOnly,
    ) -> Result<Option<HashMap<String, FileDiffLines>>, ClientError> {
        const TASK: &str = "compare the pushed commits";
        // The changed files are only listed in the first page.
        // Each page also lists the compared commits, which are not needed here.
        let url = Url::parse_with_params(
            self.api_url
                .join(format!("repos/{}/compare/{base}...{}", self.repo, self.sha).as_str())?
                .as_str(),
            &[("per_page", "1"), ("page", "1")],
        )?;
        let request = self.make_api_request(&self.client, url, Method::GET, None, None)?;
        let response = self
            .send_api_request(&self.client, request, &self.rate_limit_headers)
            .await
            .map_err(|e| e.add_request_context(TASK))?;
        if let Err(e) = response.error_for_status_ref() {
            log::warn!(
                "Failed to {TASK}: {e:?}\nOnly using the changes of commit {}",
                self.sha
            );
            return Ok(None);
        }
        let comparison =
            serde_json::from_str::<serde_structs::PushEventFiles>(&response.text().await?)
                .map_err(|e| ClientError::json("deserialize list of changed files", e))?;
        let is_single_commit_push = comparison.total_commits.unwrap_or(comparison.commits.len())
            == 1
            && comparison.commits.first().is_some_and(|commit| {
                commit.sha == self.sha
                    && commit.parents.len() == 1
                    && commit
                        .parents
                        .first()
                        .is_some_and(|parent| parent.sha == base)
            });
        if comparison.files.len() >= Self::COMPARE_FILES_LIMIT && is_single_commit_push {
            log::debug!(
                "Comparison reached GitHub's {}-file limit for a single-commit push. \
                Using the paginated commit-files endpoint.",
                Self::COMPARE_FILES_LIMIT
            );
            return Ok(None);
        }
        let files_list = comparison.files;
        if files_list.len() >= Self::COMPARE_FILES_LIMIT {
            log::warn!(
                "GitHub lists at most {} changed files when comparing commits. \
                Some files changed by this push may be missing.",
                Self::COMPARE_FILES_LIMIT
            );
        }
        let mut files = HashMap::new();
        Self::collect_changed_files(files_list, file_filter, lines_changed_only, &mut files)?;
        Ok(Some(files))
    }
}

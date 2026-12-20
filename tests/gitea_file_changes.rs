#![cfg(all(feature = "file-changes", feature = "gitea"))]
use jiff::Timestamp;
mod common;
use common::{EventType, logger_init};
use mockito::Server;
use tempfile::{NamedTempFile, TempDir};

use git_bot_feedback::{
    DiffHunkHeader, FileFilter, LinesChangedOnly, RestApiClient, RestClientError,
    client::GiteaApiClient, error::DiffError,
};
use std::{env, io::Write, path::Path};

#[derive(Default)]
struct TestParams {
    event_t: EventType,
    fail_serde_diff: bool,
    fail_serde_event_payload: bool,
    no_event_payload: bool,
    fail_request: bool,
    /// Only set the env vars that Gitea's act_runner sets (`GITHUB_*`).
    runner_env: bool,
}

const REPO: &str = "2bndy5/git-bot-feedback";
const SHA: &str = "DEADBEEF";
const PR: u8 = 42;
const TOKEN: &str = "123456";
const EVENT_PAYLOAD: &str =
    r#"{"pull_request": {"state": "open", "locked": false, "draft": false, "number": 42}}"#;
const RESET_RATE_LIMIT_HEADER: &str = "x-ratelimit-reset";
const REMAINING_RATE_LIMIT_HEADER: &str = "x-ratelimit-remaining";
const MALFORMED_RESPONSE_PAYLOAD: &str = r#"{"message":"Resource not accessible by integration"}"#;
const ASSET_PATH: &str = "tests/assets/file_changes/gitea/patch.diff";

async fn get_paginated_changes(lib_root: &Path, test_params: &TestParams) {
    let tmp = TempDir::new().expect("Failed to create a temp dir for test");
    let mut event_payload = NamedTempFile::new_in(tmp.path())
        .expect("Failed to spawn a tmp file for test event payload");
    if EventType::PullRequest == test_params.event_t
        && !test_params.fail_serde_event_payload
        && !test_params.no_event_payload
    {
        event_payload
            .write_all(EVENT_PAYLOAD.as_bytes())
            .expect("Failed to write data to test event payload file")
    }
    let mut server = Server::new_async().await;

    let event_name = if test_params.event_t == EventType::Push {
        "push"
    } else {
        "pull_request"
    };
    let event_path = if test_params.no_event_payload {
        Path::new("not_a_file.txt")
    } else {
        event_payload.path()
    };
    unsafe {
        env::set_var("GITEA_TOKEN", TOKEN);
        env::set_var("CI", "true");
        if test_params.runner_env {
            for name in ["REPOSITORY", "SHA", "EVENT_NAME", "EVENT_PATH", "API_URL"] {
                env::remove_var(format!("GITEA_{name}"));
            }
            env::set_var("GITHUB_REPOSITORY", REPO);
            env::set_var("GITHUB_SHA", SHA);
            env::set_var("GITHUB_EVENT_NAME", event_name);
            env::set_var("GITHUB_EVENT_PATH", event_path);
            // act_runner's value includes the API path.
            env::set_var("GITHUB_API_URL", format!("{}/api/v1", server.url()));
        } else {
            env::set_var("GITEA_REPOSITORY", REPO);
            env::set_var("GITEA_SHA", SHA);
            env::set_var("GITEA_EVENT_NAME", event_name);
            env::set_var("GITEA_EVENT_PATH", event_path);
            env::set_var("GITEA_API_URL", server.url());
        }
    }

    let reset_timestamp = (Timestamp::now().as_second() + 60).to_string();
    let asset_path = format!("{}/{ASSET_PATH}", lib_root.to_str().unwrap());

    env::set_current_dir(tmp.path()).unwrap();
    logger_init();
    log::set_max_level(log::LevelFilter::Debug);
    let gt_client = GiteaApiClient::new();
    if test_params.fail_serde_event_payload || test_params.no_event_payload {
        assert!(gt_client.is_err());
        return;
    }
    let client = gt_client.unwrap();

    let mut mocks = vec![];
    let diff_end_point = format!(
        "/api/v1/repos/{REPO}/{}.diff",
        if EventType::PullRequest == test_params.event_t {
            format!("pulls/{PR}")
        } else {
            format!("git/commits/{SHA}")
        }
    );
    let mut mock = server
        .mock("GET", diff_end_point.as_str())
        .match_header("Accept", "text/plain")
        .match_header("Authorization", format!("token {TOKEN}").as_str())
        .with_header(REMAINING_RATE_LIMIT_HEADER, "50")
        .with_header(RESET_RATE_LIMIT_HEADER, reset_timestamp.as_str());
    if test_params.fail_serde_diff {
        mock = mock.with_body(MALFORMED_RESPONSE_PAYLOAD);
    } else if test_params.fail_request {
        mock = mock.with_status(404).with_body(MALFORMED_RESPONSE_PAYLOAD);
    } else {
        mock = mock.with_body_from_file(asset_path);
    }
    mocks.push(mock.create());

    let log_scope = if test_params.event_t == EventType::Push {
        Some("push")
    } else {
        None
    };
    let file_filter = FileFilter::new(&["", "!src/**"], &["rs", "yml"], log_scope);
    let files = client
        .get_list_of_changed_files(&file_filter, &LinesChangedOnly::Off, None, false)
        .await;
    assert!(file_filter.is_file_ignored(Path::new("./Cargo.toml")));
    match files {
        Err(e) => {
            if test_params.fail_request {
                assert!(
                    matches!(e, RestClientError::RequestContext { .. }),
                    "Expected Request error, got: {e:?}"
                );
            } else if test_params.fail_serde_diff {
                assert!(
                    matches!(
                        e,
                        RestClientError::DiffError(DiffError::MalformedDiffError(_))
                    ),
                    "Expected DiffError::MalformedDiffError, got: {e:?}"
                );
            } else {
                panic!("Failed to get changed files: {e:?}");
            }
        }
        Ok(files) => {
            assert_eq!(files.len(), 10);
            let expected_file = "src/lib.rs".to_string();
            assert!(files.keys().collect::<Vec<_>>().contains(&&expected_file));
            for (file, diff_ctx) in files {
                assert!(file.starts_with("src/"));
                if file == expected_file {
                    let diff_hunk = DiffHunkHeader {
                        old_start: 1,
                        old_lines: 20,
                        new_start: 5,  // don't care
                        new_lines: 10, // don't care
                    };
                    assert!(diff_ctx.is_hunk_in_diff(&diff_hunk).is_some());
                    let diff_hunk = DiffHunkHeader {
                        old_start: 5, // don't care
                        old_lines: 0, // this is why we don't care
                        new_start: 30,
                        new_lines: 10, // don't care because old_lines is 0;
                                       // proposed hunk's old lines interpreted as
                                       // spanning 1 line at new_start
                    };
                    eprintln!(
                        "Checking that hunk {:?} is not in diff for file {:?}",
                        diff_hunk, diff_ctx
                    );
                    assert!(diff_ctx.is_hunk_in_diff(&diff_hunk).is_none());
                }
            }
        }
    }
    for mock in mocks {
        mock.assert();
    }
}

async fn test_get_changes(test_params: &TestParams) {
    let tmp_dir = TempDir::new().unwrap();
    let lib_root = env::current_dir().unwrap();
    env::set_current_dir(tmp_dir.path()).unwrap();
    get_paginated_changes(&lib_root, test_params).await;
    env::set_current_dir(lib_root.as_path()).unwrap();
    drop(tmp_dir);
}

#[tokio::test]
async fn get_push_files_paginated() {
    test_get_changes(&TestParams::default()).await
}

#[tokio::test]
async fn get_pr_files_paginated() {
    test_get_changes(&TestParams {
        event_t: EventType::PullRequest,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn get_pr_files_from_runner_env() {
    test_get_changes(&TestParams {
        event_t: EventType::PullRequest,
        runner_env: true,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn get_push_files_from_runner_env() {
    test_get_changes(&TestParams {
        runner_env: true,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn fail_push_files_paginated() {
    test_get_changes(&TestParams {
        fail_serde_diff: true,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn fail_pr_files_paginated() {
    test_get_changes(&TestParams {
        event_t: EventType::PullRequest,
        fail_serde_diff: true,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn fail_event_payload() {
    test_get_changes(&TestParams {
        event_t: EventType::PullRequest,
        fail_serde_event_payload: true,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn no_event_payload() {
    test_get_changes(&TestParams {
        event_t: EventType::PullRequest,
        no_event_payload: true,
        ..Default::default()
    })
    .await
}

#[tokio::test]
async fn fail_request() {
    test_get_changes(&TestParams {
        event_t: EventType::PullRequest,
        fail_request: true,
        ..Default::default()
    })
    .await
}

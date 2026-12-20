# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
<!-- markdownlint-disable MD024 -->

## [git-bot-feedback-py/v0.6.7] - 2026-12-20

### <!-- 4 --> 🛠️ Fixed

- Migrate from chrono to jiff by @2bndy5 in [#184](https://github.com/2bndy5/git-bot-feedback/pull/184)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.7 by @2bndy5 in [`69d2ff7`](https://github.com/2bndy5/git-bot-feedback/commit/69d2ff7f86c634af6b11ec325ada1eb382e5e4a6)

[git-bot-feedback-py/v0.6.7]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.6.6...git-bot-feedback-py/v0.6.7

Full commit diff: [`git-bot-feedback-py/v0.6.6...git-bot-feedback-py/v0.6.7`][git-bot-feedback-py/v0.6.7]

## [git-bot-feedback-py/v0.6.6] - 2026-12-11

### <!-- 4 --> 🛠️ Fixed

- Skip a new empty file in a diff by @shenxianpeng in [#180](https://github.com/2bndy5/git-bot-feedback/pull/180)
- Handle file-level comments in GitHub PR review culling by @2bndy5 in [#182](https://github.com/2bndy5/git-bot-feedback/pull/182)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.6 by @2bndy5 in [`75c5a7a`](https://github.com/2bndy5/git-bot-feedback/commit/75c5a7ab1ffea9f610406191531bc783e312431c)
- Bump version to git-bot-feedback-py/v0.6.6 by @2bndy5 in [`42e853e`](https://github.com/2bndy5/git-bot-feedback/commit/42e853ef73124c058ff9b5700cda67ceb68ad15c)

[git-bot-feedback-py/v0.6.6]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.6.5...git-bot-feedback-py/v0.6.6

Full commit diff: [`git-bot-feedback-py/v0.6.5...git-bot-feedback-py/v0.6.6`][git-bot-feedback-py/v0.6.6]

## [git-bot-feedback-py/v0.6.5] - 2026-11-23

### <!-- 4 --> 🛠️ Fixed

- Explain that a private project needs a token by @shenxianpeng in [#176](https://github.com/2bndy5/git-bot-feedback/pull/176)
- Remove the request for changes when no concerns remain by @shenxianpeng in [#175](https://github.com/2bndy5/git-bot-feedback/pull/175)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.5 by @2bndy5 in [`fa7854b`](https://github.com/2bndy5/git-bot-feedback/commit/fa7854bf59a738ffdcf7f7d94b4ba43db325fc39)
- Bump version to git-bot-feedback-py/v0.6.5 by @2bndy5 in [`7ca3e76`](https://github.com/2bndy5/git-bot-feedback/commit/7ca3e76b449197d07871e21233ae80874bb2034a)

[git-bot-feedback-py/v0.6.5]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.6.4...git-bot-feedback-py/v0.6.5

Full commit diff: [`git-bot-feedback-py/v0.6.4...git-bot-feedback-py/v0.6.5`][git-bot-feedback-py/v0.6.5]

## [git-bot-feedback-py/v0.6.4] - 2026-11-21

### <!-- 4 --> 🛠️ Fixed

- Count untracked files, handle first commit, one-line output by @shenxianpeng in [#173](https://github.com/2bndy5/git-bot-feedback/pull/173)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.4 by @2bndy5 in [`cf9da3f`](https://github.com/2bndy5/git-bot-feedback/commit/cf9da3fd34570ba5d1e5a67cab55f717fc305b35)
- Bump version to git-bot-feedback-py/v0.6.4 by @2bndy5 in [`2774bf1`](https://github.com/2bndy5/git-bot-feedback/commit/2774bf13dde91c4225bce5b54d60424090a25e33)

[git-bot-feedback-py/v0.6.4]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.6.3...git-bot-feedback-py/v0.6.4

Full commit diff: [`git-bot-feedback-py/v0.6.3...git-bot-feedback-py/v0.6.4`][git-bot-feedback-py/v0.6.4]

## [git-bot-feedback-py/v0.6.3] - 2026-11-16

### <!-- 4 --> 🛠️ Fixed

- Use GH commit API endpoint as fallback by @2bndy5 in [#172](https://github.com/2bndy5/git-bot-feedback/pull/172)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.3 by @2bndy5 in [`a3312f4`](https://github.com/2bndy5/git-bot-feedback/commit/a3312f43d0573156401fa139f9a1159e6194dc50)
- Bump version to git-bot-feedback-py/v0.6.3 by @2bndy5 in [`dc6fd46`](https://github.com/2bndy5/git-bot-feedback/commit/dc6fd463fbf62e2f675e1b49cf0d47924265e34f)

[git-bot-feedback-py/v0.6.3]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.6.2...git-bot-feedback-py/v0.6.3

Full commit diff: [`git-bot-feedback-py/v0.6.2...git-bot-feedback-py/v0.6.3`][git-bot-feedback-py/v0.6.3]

## [git-bot-feedback-py/v0.6.2] - 2026-11-16

### <!-- 4 --> 🛠️ Fixed

- Get the right changed files for `pull_request_target` and multi-commit pushes by @shenxianpeng in [#168](https://github.com/2bndy5/git-bot-feedback/pull/168)
- Skip files without line changes when lines-changed-only is on by @shenxianpeng in [#170](https://github.com/2bndy5/git-bot-feedback/pull/170)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.2 by @2bndy5 in [`d314a30`](https://github.com/2bndy5/git-bot-feedback/commit/d314a3083421cff41b6ee62ac51a70dea4549a58)
- Bump version to git-bot-feedback-py/v0.6.2 by @2bndy5 in [`45272d3`](https://github.com/2bndy5/git-bot-feedback/commit/45272d389db3b8ea9c37d786bf68021f127b9582)

[git-bot-feedback-py/v0.6.2]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.6.1...git-bot-feedback-py/v0.6.2

Full commit diff: [`git-bot-feedback-py/v0.6.1...git-bot-feedback-py/v0.6.2`][git-bot-feedback-py/v0.6.2]

## [git-bot-feedback-py/v0.6.1] - 2026-11-06

### <!-- 4 --> 🛠️ Fixed

- Use same-origin redirect policy by @2bndy5 in [#165](https://github.com/2bndy5/git-bot-feedback/pull/165)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.1 by @2bndy5 in [`1eb37b3`](https://github.com/2bndy5/git-bot-feedback/commit/1eb37b3dc60bac0465f8f7e03ca3572671b4a48b)
- Bump version to git-bot-feedback-py/v0.6.1 by @2bndy5 in [`cb36ab9`](https://github.com/2bndy5/git-bot-feedback/commit/cb36ab94704cf198a902a6a36a04078484364901)

[git-bot-feedback-py/v0.6.1]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.6.0...git-bot-feedback-py/v0.6.1

Full commit diff: [`git-bot-feedback-py/v0.6.0...git-bot-feedback-py/v0.6.1`][git-bot-feedback-py/v0.6.1]

## [git-bot-feedback-py/v0.6.0] - 2026-11-06

### <!-- 1 --> 🚀 Added

- Add `RestApiClient::is_pr_same_remote()` by @2bndy5 in [#160](https://github.com/2bndy5/git-bot-feedback/pull/160)
- Add request, response, and error types by @2bndy5 in [#161](https://github.com/2bndy5/git-bot-feedback/pull/161)

### <!-- 4 --> 🛠️ Fixed

- Use the API root set by Gitea's runner and fill in missing methods by @shenxianpeng in [#162](https://github.com/2bndy5/git-bot-feedback/pull/162)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.12.0 by @2bndy5 in [`eae30be`](https://github.com/2bndy5/git-bot-feedback/commit/eae30be526aa3ee97954ab314a45b1569f2e3c7d)
- Bump version to git-bot-feedback-py/v0.6.0 by @2bndy5 in [`7b03713`](https://github.com/2bndy5/git-bot-feedback/commit/7b037137a2143f092c516d6e5d15d6eb2e90e507)

### <!-- 9 --> 🗨️ Changed

- Eliminate fallback to "unknown" event name by @2bndy5 in [#164](https://github.com/2bndy5/git-bot-feedback/pull/164)

[git-bot-feedback-py/v0.6.0]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.5.1...git-bot-feedback-py/v0.6.0

Full commit diff: [`git-bot-feedback-py/v0.5.1...git-bot-feedback-py/v0.6.0`][git-bot-feedback-py/v0.6.0]

## [git-bot-feedback-py/v0.5.1] - 2026-10-28

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback-py/v0.5.1 by @2bndy5 in [`082c761`](https://github.com/2bndy5/git-bot-feedback/commit/082c76147cb01b032957a3a1b13b03fe8811e6a1)

[git-bot-feedback-py/v0.5.1]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.5.0...git-bot-feedback-py/v0.5.1

Full commit diff: [`git-bot-feedback-py/v0.5.0...git-bot-feedback-py/v0.5.1`][git-bot-feedback-py/v0.5.1]

## [git-bot-feedback-py/v0.5.0] - 2026-10-27

### <!-- 1 --> 🚀 Added

- Support Forgejo Actions by @shenxianpeng in [#154](https://github.com/2bndy5/git-bot-feedback/pull/154)

### <!-- 4 --> 🛠️ Fixed

- Add impl for `GitlabApiClient::workspace_root()` by @2bndy5 in [#153](https://github.com/2bndy5/git-bot-feedback/pull/153)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.11.0 by @2bndy5 in [`b6d5b08`](https://github.com/2bndy5/git-bot-feedback/commit/b6d5b085a1a43268818b1c4ded00e62fc649b15a)
- Bump version to git-bot-feedback-py/v0.5.0 by @2bndy5 in [`cb29715`](https://github.com/2bndy5/git-bot-feedback/commit/cb29715f0b00cf8c2d3c4653ede9e2a807f3a377)

[git-bot-feedback-py/v0.5.0]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.4.0...git-bot-feedback-py/v0.5.0

Full commit diff: [`git-bot-feedback-py/v0.4.0...git-bot-feedback-py/v0.5.0`][git-bot-feedback-py/v0.5.0]

## [git-bot-feedback-py/v0.4.0] - 2026-10-27

### <!-- 1 --> 🚀 Added

- Add GitLab support by @shenxianpeng in [#146](https://github.com/2bndy5/git-bot-feedback/pull/146)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.10.0 by @2bndy5 in [`cb5351a`](https://github.com/2bndy5/git-bot-feedback/commit/cb5351aa30c18e2d3c94235d0c932a7e93b8f254)
- Bump version to git-bot-feedback-py/v0.4.0 by @2bndy5 in [`93206e7`](https://github.com/2bndy5/git-bot-feedback/commit/93206e7265cadfa30d2833ba8da11d8e7dfd7c09)

[git-bot-feedback-py/v0.4.0]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.3.0...git-bot-feedback-py/v0.4.0

Full commit diff: [`git-bot-feedback-py/v0.3.0...git-bot-feedback-py/v0.4.0`][git-bot-feedback-py/v0.4.0]

## [git-bot-feedback-py/v0.3.0] - 2026-10-22

### <!-- 1 --> 🚀 Added

- Add `workspace_root()` and `nearest_git_root()` helpers by @shenxianpeng in [#148](https://github.com/2bndy5/git-bot-feedback/pull/148)

### <!-- 4 --> 🛠️ Fixed

- Match a plain path pattern without checking the file system by @shenxianpeng in [#147](https://github.com/2bndy5/git-bot-feedback/pull/147)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.9.0 by @2bndy5 in [`57686f2`](https://github.com/2bndy5/git-bot-feedback/commit/57686f22f7f8ee3e5f8a1df53974af78d82c5d08)
- Bump version to git-bot-feedback-py/v0.3.0 by @2bndy5 in [`8086fac`](https://github.com/2bndy5/git-bot-feedback/commit/8086fac1dd0cd31d2c1b1c30388d2c211b823d8e)

[git-bot-feedback-py/v0.3.0]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.9...git-bot-feedback-py/v0.3.0

Full commit diff: [`git-bot-feedback-py/v0.2.9...git-bot-feedback-py/v0.3.0`][git-bot-feedback-py/v0.3.0]

## [git-bot-feedback-py/v0.2.9] - 2026-10-20

### <!-- 4 --> 🛠️ Fixed

- Use GITHUB_GRAPHQL_URL for GraphQL requests by @shenxianpeng in [#143](https://github.com/2bndy5/git-bot-feedback/pull/143)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.8 by @2bndy5 in [`8c71b01`](https://github.com/2bndy5/git-bot-feedback/commit/8c71b0188cb9106dcd2fdba4d7cadaf99e34463a)
- Bump version to git-bot-feedback-py/v0.2.9 by @2bndy5 in [`be785a5`](https://github.com/2bndy5/git-bot-feedback/commit/be785a532daa9e6a0fbc7b2d2f31decabe850dfb)

[git-bot-feedback-py/v0.2.9]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.8...git-bot-feedback-py/v0.2.9

Full commit diff: [`git-bot-feedback-py/v0.2.8...git-bot-feedback-py/v0.2.9`][git-bot-feedback-py/v0.2.9]

## New Contributors

- @shenxianpeng made their first contribution in [#143](https://github.com/2bndy5/git-bot-feedback/pull/143)

## [git-bot-feedback-py/v0.2.8] - 2026-10-20

### <!-- 4 --> 🛠️ Fixed

- Conditionally prepend marker to Gitea PR review summary by @2bndy5 in [#141](https://github.com/2bndy5/git-bot-feedback/pull/141)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.7 by @2bndy5 in [`6db742e`](https://github.com/2bndy5/git-bot-feedback/commit/6db742e3cd81c9faa2c8eb1efe63da6831557c50)
- Bump version to git-bot-feedback-py/v0.2.8 by @2bndy5 in [`9606bf3`](https://github.com/2bndy5/git-bot-feedback/commit/9606bf368bc4e6b7313f3503278c1d3a0f886ef6)

[git-bot-feedback-py/v0.2.8]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.7...git-bot-feedback-py/v0.2.8

Full commit diff: [`git-bot-feedback-py/v0.2.7...git-bot-feedback-py/v0.2.8`][git-bot-feedback-py/v0.2.8]

## [git-bot-feedback-py/v0.2.7] - 2026-10-20

### <!-- 4 --> 🛠️ Fixed

- Ensure `GITHUB_API_URL` ends with a `/` by @2bndy5 in [#140](https://github.com/2bndy5/git-bot-feedback/pull/140)
- Conditionally prepend marker to PR review summary by @2bndy5 in [#139](https://github.com/2bndy5/git-bot-feedback/pull/139)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.6 by @2bndy5 in [`9e1f04d`](https://github.com/2bndy5/git-bot-feedback/commit/9e1f04dccc46ed7a939741a697f593ddc543e51e)
- Bump version to git-bot-feedback-py/v0.2.7 by @2bndy5 in [`021043e`](https://github.com/2bndy5/git-bot-feedback/commit/021043e6e87736b07dd49feba21377d68e6b69a3)

[git-bot-feedback-py/v0.2.7]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.6...git-bot-feedback-py/v0.2.7

Full commit diff: [`git-bot-feedback-py/v0.2.6...git-bot-feedback-py/v0.2.7`][git-bot-feedback-py/v0.2.7]

## [git-bot-feedback-py/v0.2.6] - 2026-10-06

### <!-- 4 --> 🛠️ Fixed

- Add log grouping functions to python wrapper by @2bndy5 in [#133](https://github.com/2bndy5/git-bot-feedback/pull/133)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback-py/v0.2.6 by @2bndy5 in [`790816f`](https://github.com/2bndy5/git-bot-feedback/commit/790816f60d781a9e514de742865e7c8de6e41dad)

[git-bot-feedback-py/v0.2.6]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.5...git-bot-feedback-py/v0.2.6

Full commit diff: [`git-bot-feedback-py/v0.2.5...git-bot-feedback-py/v0.2.6`][git-bot-feedback-py/v0.2.6]

## [git-bot-feedback-py/v0.2.5] - 2026-10-04

### <!-- 4 --> 🛠️ Fixed

- Match descendants of a given glob pattern by @2bndy5 in [#132](https://github.com/2bndy5/git-bot-feedback/pull/132)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.5 by @2bndy5 in [`55b72b7`](https://github.com/2bndy5/git-bot-feedback/commit/55b72b7e472fc6e2f33d0d76a20d0d0c2ab3cd9f)
- Bump version to git-bot-feedback-py/v0.2.5 by @2bndy5 in [`02ed42d`](https://github.com/2bndy5/git-bot-feedback/commit/02ed42d76f20087dbe73b56a6db67aa9041ee23a)

[git-bot-feedback-py/v0.2.5]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.4...git-bot-feedback-py/v0.2.5

Full commit diff: [`git-bot-feedback-py/v0.2.4...git-bot-feedback-py/v0.2.5`][git-bot-feedback-py/v0.2.5]

## [git-bot-feedback-py/v0.2.4] - 2026-10-02

### <!-- 6 --> 📦 Dependency updates

- Bump pyo3 to v0.29.3 and others by @2bndy5 in [#129](https://github.com/2bndy5/git-bot-feedback/pull/129)
- Bump version to git-bot-feedback/v0.8.4 by @2bndy5 in [`41a9014`](https://github.com/2bndy5/git-bot-feedback/commit/41a90143260cd11d9597ecb09fc1b6dd41b793cd)
- Bump version to git-bot-feedback-py/v0.2.4 by @2bndy5 in [`fc345db`](https://github.com/2bndy5/git-bot-feedback/commit/fc345dba18ecb0bc7d587542854115b317db2226)

[git-bot-feedback-py/v0.2.4]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.3...git-bot-feedback-py/v0.2.4

Full commit diff: [`git-bot-feedback-py/v0.2.3...git-bot-feedback-py/v0.2.4`][git-bot-feedback-py/v0.2.4]

## [git-bot-feedback-py/v0.2.3] - 2026-09-26

### <!-- 1 --> 🚀 Added

- Log link to view step summary by @Copilot in [#125](https://github.com/2bndy5/git-bot-feedback/pull/125)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.3 by @2bndy5 in [`131efb2`](https://github.com/2bndy5/git-bot-feedback/commit/131efb2fa166d48b7467abd16e43e01c52e2d0fd)
- Bump version to git-bot-feedback-py/v0.2.3 by @2bndy5 in [`f4d9298`](https://github.com/2bndy5/git-bot-feedback/commit/f4d9298b02b5675bdfa977ce218651aed9278c16)

[git-bot-feedback-py/v0.2.3]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.2...git-bot-feedback-py/v0.2.3

Full commit diff: [`git-bot-feedback-py/v0.2.2...git-bot-feedback-py/v0.2.3`][git-bot-feedback-py/v0.2.3]

## New Contributors

- @Copilot made their first contribution in [#125](https://github.com/2bndy5/git-bot-feedback/pull/125)

## [git-bot-feedback-py/v0.2.2] - 2026-09-24

### <!-- 4 --> 🛠️ Fixed

- Improve Github client's `get_list_of_changed_files()` by @2bndy5 in [#123](https://github.com/2bndy5/git-bot-feedback/pull/123)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.2 by @2bndy5 in [`0e5400a`](https://github.com/2bndy5/git-bot-feedback/commit/0e5400a13f9ee9db19faff7d01a7f70c6869ae42)
- Bump version to git-bot-feedback-py/v0.2.2 by @2bndy5 in [`97831d5`](https://github.com/2bndy5/git-bot-feedback/commit/97831d5b783f08dc524dc0a7e474374bdfcb685e)

[git-bot-feedback-py/v0.2.2]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.1...git-bot-feedback-py/v0.2.2

Full commit diff: [`git-bot-feedback-py/v0.2.1...git-bot-feedback-py/v0.2.2`][git-bot-feedback-py/v0.2.2]

## [git-bot-feedback-py/v0.2.1] - 2026-07-14

### <!-- 4 --> 🛠️ Fixed

- Output only diff using `git show` by @2bndy5 in [#102](https://github.com/2bndy5/git-bot-feedback/pull/102)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.1 by @2bndy5 in [`71dac26`](https://github.com/2bndy5/git-bot-feedback/commit/71dac265a5919e02ec2a6c54ee3dd1bebfb5d156)
- Bump version to git-bot-feedback-py/v0.2.1 by @2bndy5 in [`1d72f77`](https://github.com/2bndy5/git-bot-feedback/commit/1d72f7799130a7386a2f60da1063a97c7cab39a5)

[git-bot-feedback-py/v0.2.1]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.2.0...git-bot-feedback-py/v0.2.1

Full commit diff: [`git-bot-feedback-py/v0.2.0...git-bot-feedback-py/v0.2.1`][git-bot-feedback-py/v0.2.1]

## [git-bot-feedback-py/v0.2.0] - 2026-07-01

### <!-- 1 --> 🚀 Added

- Add Gitea support by @2bndy5 in [#94](https://github.com/2bndy5/git-bot-feedback/pull/94)

### <!-- 4 --> 🛠️ Fixed

- Fail on unsuccessful return code from request for file changes by @2bndy5 in [#95](https://github.com/2bndy5/git-bot-feedback/pull/95)
- Trim line endings from file names when parsing diff strings by @2bndy5 in [#97](https://github.com/2bndy5/git-bot-feedback/pull/97)
- Fail on parsing erroneous diff by @2bndy5 in [#98](https://github.com/2bndy5/git-bot-feedback/pull/98)
- Move option's value instead of cloning it by @2bndy5 in [#99](https://github.com/2bndy5/git-bot-feedback/pull/99)

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.8.0 by @2bndy5 in [`d6070e7`](https://github.com/2bndy5/git-bot-feedback/commit/d6070e7d41cdc8a1c01c5f3a69a16aa8bdff0d25)
- Bump version to git-bot-feedback-py/v0.2.0 by @2bndy5 in [`17d58f4`](https://github.com/2bndy5/git-bot-feedback/commit/17d58f4b2e4b2f9cd229584648dd35f3a2d736f7)

### <!-- 8 --> 📝 Documentation

- Expand on some methods' doc comments by @2bndy5 in [#96](https://github.com/2bndy5/git-bot-feedback/pull/96)

[git-bot-feedback-py/v0.2.0]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.1.0...git-bot-feedback-py/v0.2.0

Full commit diff: [`git-bot-feedback-py/v0.1.0...git-bot-feedback-py/v0.2.0`][git-bot-feedback-py/v0.2.0]

## [git-bot-feedback-py/v0.1.0] - 2026-06-29

### <!-- 6 --> 📦 Dependency updates

- Bump version to git-bot-feedback/v0.7.1 by @2bndy5 in [`5011a04`](https://github.com/2bndy5/git-bot-feedback/commit/5011a04d4806b08e54a1ed2ba456badb7622e682)
- Bump version to git-bot-feedback-py/v0.1.0 by @2bndy5 in [`c02c181`](https://github.com/2bndy5/git-bot-feedback/commit/c02c181b8ef8f5c3f825c334e02af2765c2a5cea)

### <!-- 9 --> 🗨️ Changed

- Change to LGPL-3.0-or-later license by @2bndy5 in [#93](https://github.com/2bndy5/git-bot-feedback/pull/93)

[git-bot-feedback-py/v0.1.0]: https://github.com/2bndy5/git-bot-feedback/compare/git-bot-feedback-py/v0.0.1...git-bot-feedback-py/v0.1.0

Full commit diff: [`git-bot-feedback-py/v0.0.1...git-bot-feedback-py/v0.1.0`][git-bot-feedback-py/v0.1.0]

## [git-bot-feedback-py/v0.0.1] - 2026-06-29

### <!-- 1 --> 🚀 Added

- Implement GitHub client by @2bndy5 in [#1](https://github.com/2bndy5/git-bot-feedback/pull/1)
- List file changes by @2bndy5 in [#11](https://github.com/2bndy5/git-bot-feedback/pull/11)
- Allow custom base for local diff by @2bndy5 in [#30](https://github.com/2bndy5/git-bot-feedback/pull/30)
- Propagate more errors to user for adequate handling by @2bndy5 in [#31](https://github.com/2bndy5/git-bot-feedback/pull/31)
- Use helper functions to reduce error handling code by @2bndy5 in [#33](https://github.com/2bndy5/git-bot-feedback/pull/33)
- Comprehensive output variable validation by @2bndy5 in [#35](https://github.com/2bndy5/git-bot-feedback/pull/35)
- Support file annotations by @2bndy5 in [#37](https://github.com/2bndy5/git-bot-feedback/pull/37)
- Support PR reviews by @2bndy5 in [#34](https://github.com/2bndy5/git-bot-feedback/pull/34)
- Expose `debug_enabled` and `event_name` by @2bndy5 in [#60](https://github.com/2bndy5/git-bot-feedback/pull/60)
- Implement Display for LinesChangedOnly by @2bndy5 in [#59](https://github.com/2bndy5/git-bot-feedback/pull/59)
- Add `init_client()` and `LocalClient` by @2bndy5 in [#61](https://github.com/2bndy5/git-bot-feedback/pull/61)
- Allow custom user-agent header value by @2bndy5 in [#62](https://github.com/2bndy5/git-bot-feedback/pull/62)
- Revise `FileFilter::walk_dir()` by @2bndy5 in [#78](https://github.com/2bndy5/git-bot-feedback/pull/78)
- Strip parent path from `walk_dir()` results by @2bndy5 in [#83](https://github.com/2bndy5/git-bot-feedback/pull/83)
- Add python bindings by @2bndy5 in [#90](https://github.com/2bndy5/git-bot-feedback/pull/90)

### <!-- 10 --> 💥 Breaking Changes

- Rename `FileFilter::is_not_ignored()` to `is_qualified()` by @2bndy5 in [#57](https://github.com/2bndy5/git-bot-feedback/pull/57)

### <!-- 4 --> 🛠️ Fixed

- Use synchronous `std::{fs, process::Command}` by @2bndy5 in [#29](https://github.com/2bndy5/git-bot-feedback/pull/29)
- Make `RestApiClient` a dyn-compatible async trait by @2bndy5 in [#36](https://github.com/2bndy5/git-bot-feedback/pull/36)
- Remove `async` from non-async functions by @2bndy5 in [#58](https://github.com/2bndy5/git-bot-feedback/pull/58)
- Use stricter linting rules by @2bndy5 in [#63](https://github.com/2bndy5/git-bot-feedback/pull/63)
- Write only 1 LF for GH output vars by @2bndy5 in [`7add27b`](https://github.com/2bndy5/git-bot-feedback/commit/7add27b0637d65e2741e05eb55e3e3e712f46236)
- Honor `ignore_index` when asserted by @2bndy5 in [#75](https://github.com/2bndy5/git-bot-feedback/pull/75)
- Strip relative path from `FileFilter::walk_dir()` results by @2bndy5 in [#84](https://github.com/2bndy5/git-bot-feedback/pull/84)
- Use correct name of PR review state that is "COMMENTED" by @2bndy5 in [#89](https://github.com/2bndy5/git-bot-feedback/pull/89)

### <!-- 6 --> 📦 Dependency updates

- Detect CI context in build-n-release.nu script by @2bndy5 in [`ae77080`](https://github.com/2bndy5/git-bot-feedback/commit/ae77080563f20f0374c4692d79d2096abbe14b66)
- Bump version to v0.1.2 by @2bndy5 in [`9c6cef4`](https://github.com/2bndy5/git-bot-feedback/commit/9c6cef41be1c2780b95cc18277bb9e180d78886f)
- Bump version to v0.1.3 by @2bndy5 in [`c5e4d9b`](https://github.com/2bndy5/git-bot-feedback/commit/c5e4d9b9ce474d26e6a92286c1b58207351cd153)
- Bump the cargo group with 3 updates by @dependabot[bot] in [#2](https://github.com/2bndy5/git-bot-feedback/pull/2)
- Bump version to v0.1.4 by @2bndy5 in [`19c6330`](https://github.com/2bndy5/git-bot-feedback/commit/19c6330e8c4aa0e4ee18482b761277bd294bb6f3)
- Bump the cargo group across 1 directory with 9 updates by @dependabot[bot] in [#10](https://github.com/2bndy5/git-bot-feedback/pull/10)
- Bump the cargo group across 1 directory with 10 updates by @dependabot[bot] in [#28](https://github.com/2bndy5/git-bot-feedback/pull/28)
- Bump the cargo group across 1 directory with 4 updates by @dependabot[bot] in [#40](https://github.com/2bndy5/git-bot-feedback/pull/40)
- Bump tokio from 1.50.0 to 1.51.0 in the cargo group by @dependabot[bot] in [#47](https://github.com/2bndy5/git-bot-feedback/pull/47)
- Bump tokio to v1.52.0 by @2bndy5 in [`b0ef1d5`](https://github.com/2bndy5/git-bot-feedback/commit/b0ef1d5668218c4c445048583e24a78fccf7664a)
- Bump version to v0.3.0 by @2bndy5 in [`c8e8341`](https://github.com/2bndy5/git-bot-feedback/commit/c8e834160052393dfe626027e5ef997033047f16)
- Bump version to v0.4.0 by @2bndy5 in [`d4406ff`](https://github.com/2bndy5/git-bot-feedback/commit/d4406ff45f9bc3a83580747e466cd157fe393efe)
- Bump version to v0.5.0 by @2bndy5 in [`83121f2`](https://github.com/2bndy5/git-bot-feedback/commit/83121f2984388b4013dc3c30b849659d5e2533d9)
- Bump version to v0.5.1 by @2bndy5 in [`2802dd0`](https://github.com/2bndy5/git-bot-feedback/commit/2802dd081cb7aac84eb5230d26a1c9a89b156b3d)
- Bump version to v0.5.2 by @2bndy5 in [`737fc35`](https://github.com/2bndy5/git-bot-feedback/commit/737fc35df6b40b8e141efb6b89ad662efaaccb35)
- Relax dependencies' constraints by @2bndy5 in [#65](https://github.com/2bndy5/git-bot-feedback/pull/65)
- Bump version to v0.5.3 by @2bndy5 in [`45325de`](https://github.com/2bndy5/git-bot-feedback/commit/45325de25efa0a650243d0b4f01315522f30c7a2)
- Bump version to v0.5.4 by @2bndy5 in [`fb588c3`](https://github.com/2bndy5/git-bot-feedback/commit/fb588c35243dc0aeffe4c17df3649a761dc50ef0)
- Bump version to v0.5.5 by @2bndy5 in [`a63f8fa`](https://github.com/2bndy5/git-bot-feedback/commit/a63f8fabfbcee2828992e039803671c81074ee2c)
- Bump version to v0.5.6 by @2bndy5 in [`de6bf8d`](https://github.com/2bndy5/git-bot-feedback/commit/de6bf8dbe144dbceca90dc00e9ce79b0a774a712)
- Bump version to v0.6.0 by @2bndy5 in [`13ea76e`](https://github.com/2bndy5/git-bot-feedback/commit/13ea76e7fe0ebbeafea7d49d9adf0cb27db13a21)
- Bump version to v0.6.1 by @2bndy5 in [`81314f2`](https://github.com/2bndy5/git-bot-feedback/commit/81314f2d71841e312ddccb49681920986ced047d)
- Bump version to git-bot-feedback/v0.7.0 by @2bndy5 in [`89edac4`](https://github.com/2bndy5/git-bot-feedback/commit/89edac47aa122fcdc67d3dd8b5c83d6228ba613e)
- Bump version to git-bot-feedback-py/v0.0.1 by @2bndy5 in [`201ceba`](https://github.com/2bndy5/git-bot-feedback/commit/201cebaf09433d557f402d896f0f2a4378d91700)

### <!-- 9 --> 🗨️ Changed

- Bump serde_json from 1.0.140 to 1.0.141 by @2bndy5 in [`e831cd8`](https://github.com/2bndy5/git-bot-feedback/commit/e831cd8b937620eb804f4efad02f683d0317eeb6)
- Fix bump-n-release script by @2bndy5 in [`b7c8ee3`](https://github.com/2bndy5/git-bot-feedback/commit/b7c8ee3fd68816c3dc2ba6583a1dd832122a2936)
- Revise `FileAnnotations` impl by @2bndy5 in [#64](https://github.com/2bndy5/git-bot-feedback/pull/64)
- Use SPDX identifier for license in crate metadata by @2bndy5 in [`ea8d88a`](https://github.com/2bndy5/git-bot-feedback/commit/ea8d88a5cfe8e655f0456be7b75884fa6347a6e0)

[git-bot-feedback-py/v0.0.1]: https://github.com/2bndy5/git-bot-feedback/compare/4d46f96eddc6f512bb7bf3600d3f9d5490ef004f...git-bot-feedback-py/v0.0.1

Full commit diff: [`4d46f96...git-bot-feedback-py/v0.0.1`][git-bot-feedback-py/v0.0.1]


<!-- generated by git-cliff -->

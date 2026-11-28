A:The job failed at the final release step:
    •    The build and artifact creation completed successfully.
    •    tauri-action then tried to create a GitHub release for tag v0.1.0.
    •    GitHub returned 403: “Resource not accessible by integration”.
This is a permissions issue: the workflow’s GITHUB_TOKEN cannot create releases. Add release permissions to .github/workflows/release.yml, for example:

YAML

permissions:
  contents: write

Also verify that the workflow is not restricted by repository settings or an organization policy that blocks GITHUB_TOKEN from creating releases.



Q: why previous builds succeeded?

A: The earlier builds likely succeeded because they did not reach GitHub release creation, or had sufficient permissions to publish a release. Rust compilation itself appears healthy in this run; the failure happens afterward.
Check the repository changes between those runs:
    •    Was release/tag creation added or changed in .github/workflows/release.yml?
    •    Did a workflow previously use a Personal Access Token or TAURI_SIGNING_PRIVATE_KEY rather than GITHUB_TOKEN?
    •    Was GITHUB_TOKEN permissions behavior recently changed by repository or organization settings?
    •    Did GitHub Actions permissions default to read-only or become restricted?
    •    Did a previous workflow run on a branch where GITHUB_TOKEN had different permissions?
The decisive difference is likely permission or trigger context: this run had a 403 specifically for POST /repos/{owner}/{repo}/releases. Configure:

YAML

permissions:
  contents: write

and make sure the release action receives the token:

YAML

env:
  GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}

If it already exists, inspect the failed run and compare its workflow version against a known successful run.



Q: please noticed, we set the new release version back as 0.1.0 from early lagrger releases, did this cause the problem?

A: Not by itself. The log shows the workflow tried to create a release for v0.1.0, and GitHub rejected the request with 403, “Resource not accessible by integration.” That points to the workflow token’s permissions—not the version number.
Rolling back to 0.1.0 could still matter if the v0.1.0 tag or release already exists. Once the permissions issue is fixed, trying to create that release again may fail with a separate duplicate-tag/release error. Check whether v0.1.0 already exists; if it does, either use a new version/tag or intentionally update/reuse the existing release.

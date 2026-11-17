# Updates replace a cached interface — 18 November 2026

The installed Windows app could update correctly while its WebView kept an older interface.
Legacy entry pages had no explicit cache policy, so the browser could treat them as fresh and
never ask the new server for the updated HTML.

The desktop now opens `/?v=<app version>` at startup and after server recovery. This bypasses
legacy cached entry pages without changing the origin or removing browser preferences. The
server's interface-file fallback sends `Cache-Control: no-cache`, including on HEAD and 304
responses. Cached files remain usable after validation; unchanged files need no new body.
API routes and course-media routes keep their existing behavior.

## Regression checks

- Added HTTP tests first. Both failed on the missing cache policy before the fix, then passed.
  They cover `/`, explicit HTML, SPA fallback, JavaScript, CSS, HEAD, unchanged conditional
  requests and changed HTML returned against the old ETag.
- Navigation tests cover different release URLs, a stable URL within one release, unchanged
  origin and encoded version metadata. Startup and recovery share the helper.
- Used the real released 0.1.7 Windows executable to prime an isolated WebView2 profile, with
  its index's Last-Modified date moved back 30 days. Closed it, replaced its server's HTML,
  and relaunched using the same data folder, port and profile. The window still showed 0.1.7,
  while an uncached probe fetched the new HTML. This reproduces the actual stale-page bug.
- The legacy executable failed the regression's versioned-entry requirement as expected.
  With the same legacy-cache fixture, the fixed 0.1.8 executable opened
  `http://127.0.0.1:17988/?v=0.1.8`, showed 0.1.8 without a hard refresh, retained a saved theme
  and preference marker, and served the new cache policy. All three stages passed.

The positive native run used the finished packaging executable and runtime. The desktop
executable, server and web index extracted from the final installer have identical hashes.
Retained-profile evidence is under ignored
`desktop/target/windows-cache-000a794078f24e9e919144d6703cf8f1/evidence`.

Repeat with extracted legacy and updated installer directories, from the repository root:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File desktop/scripts/windows-cache.test.ps1 `
  -LegacyApp '<extracted 0.1.7 app>' -UpdatedApp '<extracted 0.1.8 app>'
```

The harness copies the legacy app into a unique fixture under `desktop/target`, uses its own
data, logs and WebView profile, and uses ports 17988/19228. It closes each scratch app and checks
that its listeners stop. It never clears the profile between stages or uses port 7878.

## Other checks and artifact

- Web typecheck, isolated production build and all 240 unit tests passed.
- Server formatting, strict all-target/all-feature Clippy and all 151 tests passed.
- Desktop formatting, strict release all-target/all-feature Clippy and 33 tests passed;
  two subprocess fixtures remain ignored and are exercised by the process-tree tests.
- Python: 47 passed, one skipped. Release scripts: 13 passed, optional signer roundtrip skipped.
  The actual installer signature and signed version were verified with the existing public key.
- Windows build safety checks passed. Read-only code review found no actionable defects.
- Final installer integrity passed for 4,771 files. Its extracted app passed synthetic recording,
  upload, bundled analysis, playback and saving on scratch ports 17989/19229, then closed cleanly.
  Evidence: `desktop/target/windows-smoke-0.1.8-evidence`.

Signed Windows installer: `desktop/dist/Lilt-0.1.8-x64-setup.exe`, 166,907,879 bytes.
SHA-256: `c8e32967494afffa225723c1bed5c756a0c148a65d93a0f24b9499b4b51eb6ec`.

This validates retained-cache startup across app versions and the packaged runtime. It does not
exercise the full older-app installer handoff, a clean-machine installation, physical audio or
native Mac behavior. The owner's installed app and practice data were untouched. This build
has not been published.

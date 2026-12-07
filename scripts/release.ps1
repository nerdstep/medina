<#
.SYNOPSIS
  Cuts a release of an app: sets the version, dates the changelog, commits, tags v<version>
  and pushes.

.DESCRIPTION
  An app runs this from its own folder, through the `release` script in its package.json:

    bun run release 0.3.0

  The pushed tag starts the app's Release workflow on GitHub, which runs its checks on the
  tagged commit and builds the installers into a draft release. Check the draft on GitHub,
  then publish it. Installed copies update once it's published.

  Before tagging, this checks that main is pushed, that CI passed on it, and that CHANGELOG.md
  has entries under "## Unreleased". The version lives only in the app's Cargo.toml
  (tauri.conf.json falls back to it).

.PARAMETER Name
  The app's name, for the tag's message.

.PARAMETER Version
  The new version, like 1.2.3.

.PARAMETER Manifest
  The Cargo.toml that holds the app's version.

.PARAMETER DryRun
  Does every check and every edit, shows what would be committed, then puts the files back.
  Nothing is committed, tagged or pushed.

.EXAMPLE
  pwsh node_modules/@nerdstep/medina/scripts/release.ps1 -Name ROCI 0.3.0 -DryRun
#>
param(
  [Parameter(Mandatory)][string]$Name,
  [Parameter(Mandatory, Position = 0)][string]$Version,
  [string]$Manifest = 'src-tauri/Cargo.toml',
  [switch]$DryRun
)

$ErrorActionPreference = 'Stop'

function Invoke-Git {
  git @args
  if ($LASTEXITCODE -ne 0) { throw "git $args failed" }
}

# Before anything changes: a missing tool halfway through would leave edited files behind.
foreach ($tool in 'git', 'gh', 'cargo') {
  if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "$tool isn't on PATH." }
}

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version should look like 1.2.3, not '$Version'." }
$tag = "v$Version"
$changelog = 'CHANGELOG.md'
foreach ($file in $Manifest, $changelog) {
  if (-not (Test-Path $file)) { throw "There's no $file here. Run this from the app's folder." }
}

# The tree, the tag and the remote.
if ((git branch --show-current) -ne 'main') { throw 'Release from main.' }
if (git status --porcelain) { throw 'Commit or stash your changes first.' }
Invoke-Git fetch --quiet origin
$head = git rev-parse HEAD
if ($head -ne (git rev-parse origin/main)) { throw 'main and origin/main differ. Push (or pull) first, and let CI run.' }
git rev-parse --quiet --verify "refs/tags/$tag" > $null
if ($LASTEXITCODE -eq 0) { throw "Tag $tag already exists." }

# CI on the commit being released. The Release workflow runs it again on the tagged commit;
# this just fails sooner.
$ci = gh run list --workflow ci.yml --commit $head --event push --limit 1 --json status,conclusion,url | ConvertFrom-Json
if (-not $ci) { throw "No CI run for $($head.Substring(0, 7)) yet." }
if ($ci[0].status -ne 'completed') { throw "CI is still running: $($ci[0].url)" }
if ($ci[0].conclusion -ne 'success') { throw "CI $($ci[0].conclusion): $($ci[0].url)" }

# The lockfile is next to the workspace's Cargo.toml, which isn't always the app's.
$workspace = cargo locate-project --workspace --manifest-path $Manifest --message-format plain
if ($LASTEXITCODE -ne 0) { throw 'cargo locate-project failed' }
$lock = Join-Path (Split-Path $workspace) 'Cargo.lock'

# The changelog: "## Unreleased" needs entries, and they move under "## <version> (<date>)".
$log = [IO.File]::ReadAllText((Resolve-Path $changelog))
$unreleased = [regex]::Match($log, '(?ms)^## Unreleased[ \t]*\r?\n(.*?)(?=^## |\z)')
if (-not $unreleased.Success) { throw "$changelog has no '## Unreleased' section." }
if ($unreleased.Groups[1].Value.Trim() -eq '') { throw "Nothing under '## Unreleased' in $changelog. Add what changed." }
$heading = "## $Version ($(Get-Date -Format 'yyyy-MM-dd'))"
$log = $log.Remove($unreleased.Index, $unreleased.Length).Insert(
  $unreleased.Index, "## Unreleased`n`n$heading`n`n$($unreleased.Groups[1].Value.Trim())`n`n")
[IO.File]::WriteAllText((Resolve-Path $changelog), $log.TrimEnd() + "`n")

# The version.
$text = [IO.File]::ReadAllText((Resolve-Path $Manifest))
$current = [regex]::Match($text, '(?m)^version = "([^"]*)"').Groups[1].Value
if ($current -ne $Version) {
  Write-Host "Version $current -> $Version"
  $text = [regex]::new('(?m)^version = "[^"]*"').Replace($text, "version = `"$Version`"", 1)
  [IO.File]::WriteAllText((Resolve-Path $Manifest), $text)
  # Updates the app's own entry in Cargo.lock. Dependencies stay as they are.
  cargo update --workspace --manifest-path $Manifest --quiet
  if ($LASTEXITCODE -ne 0) { throw 'cargo update failed' }
}

if ($DryRun) {
  Write-Host ""
  Write-Host "A dry run. This would be committed as 'chore(release): $tag' and tagged '$Name $Version':"
  Invoke-Git --no-pager diff --stat -- $changelog $Manifest $lock
  Invoke-Git --no-pager diff --unified=1 -- $changelog $Manifest $lock
  Invoke-Git checkout --quiet -- $changelog $Manifest $lock
  Write-Host ""
  Write-Host 'The files are back as they were. Nothing was committed, tagged or pushed.'
  return
}

Invoke-Git commit --quiet -m "chore(release): $tag" -- $changelog $Manifest $lock
Invoke-Git tag -a $tag -m "$Name $Version"
# Both or neither, so a tag never points at a commit GitHub doesn't have.
Invoke-Git push --atomic origin main $tag

$repo = (git remote get-url origin) -replace '\.git$', '' -replace '^git@github\.com:', 'https://github.com/'
Write-Host ""
Write-Host "Pushed $tag. The checks and the builds take a while:"
Write-Host "  $repo/actions"
Write-Host "Then check and publish the draft:"
Write-Host "  $repo/releases"

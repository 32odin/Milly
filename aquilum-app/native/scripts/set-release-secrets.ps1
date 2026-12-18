param(
    [string]$Repo = "32odin/Milly",
    [string]$SecretsDir = (Join-Path $PSScriptRoot "..\..\..\.artifacts\release")
)

$ErrorActionPreference = 'Stop'

$gh = (Get-Command gh -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source)
if (-not $gh) {
    $fallback = Join-Path $env:ProgramFiles "GitHub CLI\gh.exe"
    if (Test-Path $fallback) { $gh = $fallback }
}
if (-not $gh) {
    throw "GitHub CLI (gh) is required. Install it, run 'gh auth login', then rerun this script."
}
& $gh auth status *> $null
if ($LASTEXITCODE -ne 0) {
    throw "GitHub CLI is not authenticated. Run 'gh auth login' first."
}

$secrets = [ordered]@{
    MILLY_UPDATE_SIGNING_KEY          = "milly-update.key"
    MILLY_UPDATE_SIGNING_KEY_PASSWORD = "password.txt"
    ANDROID_KEYSTORE                  = "android-keystore.b64"
    ANDROID_KEYSTORE_PASSWORD         = "android-keystore-password.txt"
    ANDROID_KEY_ALIAS                 = "android-key-alias.txt"
    ANDROID_KEY_PASSWORD              = "android-key-password.txt"
    ANDROID_CERT_SHA256               = "android-cert-sha256.txt"
}

$missing = @()
foreach ($entry in $secrets.GetEnumerator()) {
    $path = Join-Path $SecretsDir $entry.Value
    if (-not (Test-Path $path)) {
        $missing += $entry.Value
        continue
    }
    $value = Get-Content -Raw -Path $path
    if ([string]::IsNullOrWhiteSpace($value)) {
        throw "Secret file is empty: $path"
    }
    & $gh secret set $entry.Key --repo $Repo --body $value.Trim()
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to set GitHub secret $($entry.Key)"
    }
    Write-Host "set $($entry.Key)"
}
if ($missing.Count -gt 0) {
    Write-Warning ("Not uploaded (files missing in {0}): {1}" -f $SecretsDir, ($missing -join ", "))
    exit 1
}
Write-Host "All release secrets were set for $Repo."

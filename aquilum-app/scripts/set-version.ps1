param(
    [Parameter(Mandatory = $true, Position = 0)]
    [string]$Version,
    [string]$Root = ''
)

$ErrorActionPreference = 'Stop'

if ($Version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$') {
    throw "Version must be MAJOR.MINOR.PATCH, got '$Version'"
}

$app = if ($Root) { (Resolve-Path $Root).Path } else { Split-Path $PSScriptRoot -Parent }

function Update-FirstMatch {
    param(
        [string]$Path,
        [string]$Pattern,
        [string]$Label
    )
    $text = [IO.File]::ReadAllText($Path)
    $regex = [regex]::new($Pattern)
    if (-not $regex.IsMatch($text)) {
        throw "$Label not found in $Path"
    }
    $updated = $regex.Replace($text, '${1}' + $Version + '${2}', 1)
    [IO.File]::WriteAllText($Path, $updated, [Text.UTF8Encoding]::new($false))
}

foreach ($relative in @('core/Cargo.toml', 'native/Cargo.toml', 'android/Cargo.toml', 'cli/Cargo.toml')) {
    Update-FirstMatch -Path (Join-Path $app $relative) -Pattern '(?m)^(version\s*=\s*")[^"]+(")' -Label 'package version'
}

Update-FirstMatch -Path (Join-Path $app 'package.json') -Pattern '("version"\s*:\s*")[^"]+(")' -Label 'package.json version'

$lockJsonPath = Join-Path $app 'package-lock.json'
$lockJson = [IO.File]::ReadAllText($lockJsonPath)
$lockJson = [regex]::Replace($lockJson, '("version"\s*:\s*")[^"]+(")', '${1}' + $Version + '${2}', 2)
[IO.File]::WriteAllText($lockJsonPath, $lockJson, [Text.UTF8Encoding]::new($false))

$lockPath = Join-Path $app 'Cargo.lock'
$lock = [IO.File]::ReadAllText($lockPath)
foreach ($package in @('aquilum-core', 'aquilum-native', 'aquilum-android', 'milly-cli')) {
    $pattern = '(?m)^(\[\[package\]\]\r?\nname = "' + [regex]::Escape($package) + '"\r?\nversion = ")[^"]+(")'
    $regex = [regex]::new($pattern)
    if (-not $regex.IsMatch($lock)) {
        throw "Cargo.lock entry for $package was not found"
    }
    $lock = $regex.Replace($lock, '${1}' + $Version + '${2}', 1)
}
[IO.File]::WriteAllText($lockPath, $lock, [Text.UTF8Encoding]::new($false))

Write-Host "Milly app version set to $Version"

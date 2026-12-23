param(
    [Parameter(Mandatory = $true)][string]$AppRoot,
    [Parameter(Mandatory = $true)][string]$Version,
    [Parameter(Mandatory = $true)][string]$Out
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $AppRoot).Path
$manifest = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $root 'fuwa-app.json') | ConvertFrom-Json
$slug = [string]$manifest.slug
$text = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $root 'CHANGELOG.md')
$pattern = '(?ms)^## \[?' + [regex]::Escape($Version) + '\b[^\r\n]*\r?\n(.*?)(?=^## |\z)'
$m = [regex]::Match($text, $pattern)
if (-not $m.Success -or -not $m.Groups[1].Value.Trim()) { exit 1 }
$notes = $m.Groups[1].Value.Trim() + "`n`n### Downloads`n" +
    "- **Windows:** ``$slug-$Version-setup.exe`` (Windows may say ""unknown publisher"": More info, then Run anyway)`n" +
    "- ``SHA256SUMS.txt`` to check the file`n" +
    "- ``SHA256SUMS.txt.minisig`` the signature of that checksum file`n"
[IO.File]::WriteAllText($Out, $notes, (New-Object Text.UTF8Encoding $false))
exit 0
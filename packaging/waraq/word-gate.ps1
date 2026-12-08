# Waraq word gate, shared by the Waraq apps: fails when "craft" appears in any file of a package.
# Bytes and UTF-16 (Windows version resources) are both searched, case ignored.
#
# Skipped, and nothing else:
#   - files named LICENSE* or NOTICE* (the licences require them unchanged);
#   - "craft" with "air" directly before it ("aircraft"): a word of Brotli's built-in dictionary
#     (RFC 7932), linked in by JPEG XL decoding. Approved by the Waraq coordinator, 8 Dec 2026.
#
# Usage: pwsh word-gate.ps1 -Package <folder>
param([Parameter(Mandatory)][string] $Package)

$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath $Package -PathType Container)) { throw "no package folder $Package" }
$latin1 = [Text.Encoding]::GetEncoding(28591)
$pattern = '(?i)(?<!a\x00?i\x00?r\x00?)c\x00?r\x00?a\x00?f\x00?t'
$total = 0
$files = 0
$seen = @{}
foreach ($file in Get-ChildItem -LiteralPath $Package -Recurse -File) {
  if ($file.Name -like 'LICENSE*' -or $file.Name -like 'NOTICE*') { continue }
  $files++
  $text = $latin1.GetString([IO.File]::ReadAllBytes($file.FullName))
  $found = [regex]::Matches($text, $pattern)
  $inName = [regex]::Matches($file.Name, $pattern).Count
  Write-Output "$($file.Name): $($found.Count + $inName)"
  $total += $found.Count + $inName
  foreach ($m in $found) {
    $from = [Math]::Max(0, $m.Index - 50)
    $around = $text.Substring($from, [Math]::Min(110, $text.Length - $from)) -replace '[^\x20-\x7e]+', '.'
    $seen["$($file.Name) | $around"] = 1
  }
}
$seen.Keys | Sort-Object | Select-Object -First 400
if ($files -eq 0) { throw 'nothing was checked' }
if ($total -gt 0) { throw "$total occurrences in the package" }
Write-Output "word gate passed: $files files"

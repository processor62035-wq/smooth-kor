$ErrorActionPreference = 'Stop'
$SourceRoot = $PSScriptRoot
$InstallRoot = Join-Path $env:LOCALAPPDATA 'Smooth\ChatGPTBridge'
$HostName = 'com.smooth.chatgpt'
$Origin = (Get-Content (Join-Path $SourceRoot 'origin.txt') -Raw).Trim()
if ($Origin -notmatch '^chrome-extension://[a-p]{32}/$') { throw 'Invalid extension origin' }
$HostSource = Join-Path $SourceRoot 'smooth-chatgpt-bridge.exe'
if (-not (Test-Path $HostSource)) { throw 'Extract the complete ZIP before running Install.ps1.' }
New-Item -ItemType Directory -Force -Path $InstallRoot | Out-Null
if ([IO.Path]::GetFullPath($SourceRoot) -ne [IO.Path]::GetFullPath($InstallRoot)) {
    Copy-Item $HostSource (Join-Path $InstallRoot 'smooth-chatgpt-bridge.exe') -Force
    Copy-Item (Join-Path $SourceRoot 'extension') $InstallRoot -Recurse -Force
    Copy-Item (Join-Path $SourceRoot 'origin.txt') $InstallRoot -Force
    Copy-Item (Join-Path $SourceRoot 'Uninstall.ps1') $InstallRoot -Force
}
$ManifestPath = Join-Path $InstallRoot 'native-host.json'
$Manifest = @{
    name = $HostName
    description = 'Numerical ChatGPT usage snapshots for Smooth'
    path = (Join-Path $InstallRoot 'smooth-chatgpt-bridge.exe')
    type = 'stdio'
    allowed_origins = @($Origin)
} | ConvertTo-Json -Depth 4
[IO.File]::WriteAllText($ManifestPath, $Manifest, (New-Object Text.UTF8Encoding($false)))
foreach ($Browser in @('Google\Chrome', 'Microsoft\Edge')) {
    $Key = "HKCU:\Software\$Browser\NativeMessagingHosts\$HostName"
    New-Item -Path $Key -Force | Out-Null
    Set-Item -Path $Key -Value $ManifestPath
}
Write-Host 'Installed. Load this folder as an unpacked extension in Chrome or Edge'
Write-Host (Join-Path $InstallRoot 'extension')
Write-Host 'Then sign in at https://chatgpt.com and click the Smooth extension.'
Start-Process explorer.exe $InstallRoot

$ErrorActionPreference = 'Stop'
$SourceRoot = $PSScriptRoot
$InstallRoot = Join-Path $env:LOCALAPPDATA 'Smooth\ChatGPTBridge'
$HostName = 'com.smooth.chatgpt'
$Origin = (Get-Content (Join-Path $SourceRoot 'origin.txt') -Raw).Trim()
if ($Origin -notmatch '^chrome-extension://[a-p]{32}/$') { throw '확장 프로그램 식별자가 올바르지 않습니다.' }
$HostSource = Join-Path $SourceRoot 'smooth-chatgpt-bridge.exe'
if (-not (Test-Path $HostSource)) { throw 'ZIP 전체를 압축 해제한 뒤 Install.ps1을 실행하세요.' }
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
Write-Host '설치했습니다. Chrome 또는 Edge에서 아래 폴더를 압축 해제된 확장 프로그램으로 로드하세요.'
Write-Host (Join-Path $InstallRoot 'extension')
Write-Host 'https://chatgpt.com에 로그인한 뒤 Smooth 확장 아이콘을 클릭하세요.'
Start-Process explorer.exe $InstallRoot

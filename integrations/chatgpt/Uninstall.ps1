$ErrorActionPreference = 'Stop'
$Expected = Join-Path $env:LOCALAPPDATA 'Smooth\ChatGPTBridge\native-host.json'
foreach ($Browser in @('Google\Chrome', 'Microsoft\Edge')) {
    $Key = "HKCU:\Software\$Browser\NativeMessagingHosts\com.smooth.chatgpt"
    if ((Test-Path $Key) -and ((Get-Item $Key).GetValue('') -eq $Expected)) {
        Remove-Item $Key
    }
}
Write-Host '연결 프로그램 등록을 해제했습니다. 갱신을 중단하려면 브라우저에서도 Smooth 확장을 제거하세요.'
Write-Host '다운로드한 파일과 Smooth 설정은 보존했습니다.'

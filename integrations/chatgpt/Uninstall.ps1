$ErrorActionPreference = 'Stop'
$Expected = Join-Path $env:LOCALAPPDATA 'Smooth\ChatGPTBridge\native-host.json'
foreach ($Browser in @('Google\Chrome', 'Microsoft\Edge')) {
    $Key = "HKCU:\Software\$Browser\NativeMessagingHosts\com.smooth.chatgpt"
    if ((Test-Path $Key) -and ((Get-Item $Key).GetValue('') -eq $Expected)) {
        Remove-Item $Key
    }
}
Write-Host 'Native connection removed. Remove the Smooth extension in your browser to stop refreshes.'
Write-Host 'Downloaded files and your Smooth settings have been kept.'

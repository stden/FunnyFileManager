$ErrorActionPreference = 'Stop'
if (Get-Command UsoClient.exe -ErrorAction SilentlyContinue) {
    Start-Process UsoClient.exe -ArgumentList 'StartInteractiveScan' -NoNewWindow -ErrorAction SilentlyContinue
}
$session = New-Object -ComObject Microsoft.Update.Session
$searcher = $session.CreateUpdateSearcher()
$found = $searcher.Search('IsInstalled=0 and IsHidden=0')
$count = $found.Updates.Count
Write-Output "Pending Windows Updates: $count"
if ($count -eq 0) { exit 0 }
$principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
    [Console]::Error.WriteLine('Administrator privileges are required to install Windows updates.')
    exit 5
}
$coll = New-Object -ComObject Microsoft.Update.UpdateColl
$dlCollection = New-Object -ComObject Microsoft.Update.UpdateColl
foreach ($update in $found.Updates) {
    if (-not $update.EulaAccepted) { $update.AcceptEula() }
    [void]$coll.Add($update)
    if (-not $update.IsDownloaded) { [void]$dlCollection.Add($update) }
    Write-Output "Update: $($update.Title)"
}
if ($dlCollection.Count -gt 0) {
    $downloader = $session.CreateUpdateDownloader()
    $downloader.Updates = $dlCollection
    $dl = $downloader.Download()
    if ($dl.ResultCode -ne 2 -and $dl.ResultCode -ne 3) {
        [Console]::Error.WriteLine("Windows Update download failed (result code $($dl.ResultCode)).")
        exit 1
    }
}
$installer = $session.CreateUpdateInstaller()
$installer.Updates = $coll
$inst = $installer.Install()
Write-Output "Windows Update install result: $($inst.ResultCode), RebootRequired: $($inst.RebootRequired)"
if ($inst.ResultCode -ne 2 -and $inst.ResultCode -ne 3) {
    [Console]::Error.WriteLine("Windows Update install failed (result code $($inst.ResultCode)).")
    exit 1
}
if ($inst.RebootRequired) { exit 3010 }
exit 0

#Requires -Version 5.1
<#
.SYNOPSIS
Inspect the local RD Gateway's wait for the Network Policy Server.
.DESCRIPTION
Status is read only. Apply opts into the setting tested on Windows Server
2025 (build 26100). This is an undocumented setting. Apply accepts only the
factory state (value absent) or the exact tested DWORD. RestoreDefault
removes only that DWORD. Use RestoreDefault only if the value was originally
absent and this script created it. No network, policy or service changes.
Restart TSGateway separately in a maintenance window after a change.
#>
[CmdletBinding(SupportsShouldProcess)]
param(
    [ValidateSet('Status', 'Apply', 'RestoreDefault')]
    [string]$Action = 'Status'
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$branch = 'SOFTWARE\Microsoft\Windows NT\CurrentVersion\TerminalServerGateway\Config\Core'
$name = 'IasTimeout'
$tested = 75000
$os = Get-CimInstance -ClassName Win32_OperatingSystem
if ($os.ProductType -eq 1) { throw 'Run locally on a Windows Server RD Gateway.' }
$service = Get-Service -Name TSGateway
if ($Action -ne 'Status' -and $os.BuildNumber -ne '26100') {
    throw 'Only build 26100 was tested. Inspection only on this build.'
}

function Read-IasTimeout([Microsoft.Win32.RegistryKey]$Key) {
    $present = $Key.GetValueNames() -contains $name
    $kind = $null
    $value = $null
    if ($present) {
        $kind = $Key.GetValueKind($name)
        if ($kind -eq [Microsoft.Win32.RegistryValueKind]::DWord) {
            $value = $Key.GetValue($name)
        }
    }
    [pscustomobject]@{
        Present = $present
        Kind = [string]$kind
        Value = $value
        Matches = ($present -and $value -eq $tested)
    }
}

$base = [Microsoft.Win32.RegistryKey]::OpenBaseKey(
    [Microsoft.Win32.RegistryHive]::LocalMachine, [Microsoft.Win32.RegistryView]::Registry64)
$key = $null
try {
    $key = $base.OpenSubKey($branch, $false)
    if (-not $key) { throw 'Missing RD Gateway configuration. No key created.' }
    $before = Read-IasTimeout $key
    $after = $before
    $changed = $false
    $apply = $Action -eq 'Apply'
    if ($Action -ne 'Status' -and $before.Present -and -not $before.Matches) {
        throw 'IasTimeout has a custom value or type. Leaving it unchanged.'
    }
    if ($Action -ne 'Status' -and $apply -ne $before.Present -and
        $PSCmdlet.ShouldProcess("HKLM\$branch\$name", $Action)) {
        $key.Dispose()
        $key = $base.OpenSubKey($branch, $true)
        if (-not $key) { throw 'Cannot open the local RD Gateway configuration for writing.' }
        $current = Read-IasTimeout $key
        if ($before.Present -ne $current.Present -or $before.Matches -ne $current.Matches) {
            throw 'IasTimeout changed during inspection. No change made.'
        }
        if ($apply) {
            $key.SetValue($name, $tested, [Microsoft.Win32.RegistryValueKind]::DWord)
        } else {
            $key.DeleteValue($name, $true)
        }
        $after = Read-IasTimeout $key
        if ($after.Present -ne $apply -or $after.Matches -ne $apply) {
            throw 'Read-back differs from the intended state. Inspect IasTimeout before restarting.'
        }
        $changed = $true
        Write-Warning 'Schedule a TSGateway restart. Active remote sessions can be disconnected.'
    }
    [pscustomobject]@{
        Server = $env:COMPUTERNAME
        Build = $os.BuildNumber
        Service = [string]$service.Status
        RegistryPath = "HKLM\$branch\$name"
        Action = $Action
        Changed = $changed
        Before = $before
        After = $after
    }
} finally {
    if ($key) { $key.Dispose() }
    $base.Dispose()
}

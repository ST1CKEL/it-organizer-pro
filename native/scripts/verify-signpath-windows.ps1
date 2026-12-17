param([Parameter(Mandatory)][string]$Directory)

$ErrorActionPreference = 'Stop'
$programs = @(Get-ChildItem -LiteralPath $Directory -Force -File)
$expected = @(
    'IT-Organizer-Pro.exe', 'Organizer.Backend.exe', 'itop-legacy-import.exe',
    'itop-key-export.exe', 'itop-team-crypto.exe'
)
if ($programs.Name -ccontains 'itop-rdp.exe') {
    $expected += @(
        'itop-rdp.exe', 'libfreerdp3.dll', 'libfreerdp-client3.dll', 'libwinpr3.dll',
        'libcrypto-3-x64.dll', 'libssl-3-x64.dll', 'libwinpthread-1.dll'
    )
}
if ($programs.Count -ne $expected.Count -or (Compare-Object $expected $programs.Name -CaseSensitive)) {
    throw 'Unexpected Windows signing inventory or incomplete RDP module.'
}
foreach ($program in $programs) {
    $signature = Get-AuthenticodeSignature -LiteralPath $program.FullName
    if ($signature.Status -ne 'Valid' -or $signature.SignatureType -ne 'Authenticode') {
        throw "Missing or invalid embedded Authenticode signature on $($program.Name): $($signature.Status)"
    }
    $publisher = $signature.SignerCertificate.GetNameInfo(
        [System.Security.Cryptography.X509Certificates.X509NameType]::SimpleName, $false)
    if ($publisher -cne 'SignPath Foundation' -or $null -eq $signature.TimeStamperCertificate) {
        throw "Unexpected publisher or missing timestamp on $($program.Name)."
    }
    Write-Output "$($program.Name): valid timestamped Authenticode signature from $publisher"
}

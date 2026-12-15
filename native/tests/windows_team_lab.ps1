param([Parameter(Mandatory=$true)][string]$Mode,[string]$PayloadBase,[string]$StateFile)
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
trap {
 if($Mode -eq 'Prepare') {
  if($service -and !$service.Process.HasExited){$service.Process.Kill()}
  if($rpc -and !$rpc.HasExited){$rpc.Kill()}
  foreach($folder in @($owner,$member)){if($folder -and (Split-Path $folder -Leaf) -like 'itop-ui-team-*'){Remove-Item $folder -Recurse -Force -ErrorAction SilentlyContinue}}
 }
 throw $_
}
function Save-Json($Path,$Value) { [IO.File]::WriteAllText($Path,($Value|ConvertTo-Json -Depth 100),[Text.UTF8Encoding]::new($false)) }
function Start-Child($File,$Arguments,$Environment=@{}) {
 $si=[Diagnostics.ProcessStartInfo]::new();$si.FileName=$File;$si.Arguments=$Arguments;$si.WorkingDirectory=Split-Path $File
 $si.UseShellExecute=$false;$si.CreateNoWindow=$true;$si.RedirectStandardOutput=$true;$si.RedirectStandardError=$true
 $si.EnvironmentVariables.Remove('DOTNET_ROOT');$si.EnvironmentVariables['DOTNET_MULTILEVEL_LOOKUP']='0'
 foreach($key in @($si.EnvironmentVariables.Keys)) { if($key -like 'ITOP_UI_*') { $si.EnvironmentVariables.Remove($key) } }
 foreach($key in $Environment.Keys) { $si.EnvironmentVariables[$key]=[string]$Environment[$key] }
 $p=[Diagnostics.Process]::new();$p.StartInfo=$si;$p.Start()|Out-Null
 return @{Process=$p;Out=$p.StandardOutput.ReadToEndAsync();Err=$p.StandardError.ReadToEndAsync()}
}
function Remove-ViewDirectory($Directory) {
 # On Windows the backend may still be releasing instance.lock after its frontend exits.
 $deadline=[DateTime]::UtcNow.AddSeconds(10)
 do {
  try {Remove-Item -LiteralPath $Directory -Recurse -Force -ErrorAction Stop;return}
  catch [System.IO.IOException] {
   if([DateTime]::UtcNow -ge $deadline){throw}
   Start-Sleep -Milliseconds 200
  }
 }while(Test-Path -LiteralPath $Directory)
}
function Finish-Child($Child,$Name,$Timeout=30000) {
 $p=$Child.Process
 if(!$p.WaitForExit($Timeout)) { $p.Kill();$p.WaitForExit();throw ($Name+' timed out') }
 [IO.File]::WriteAllText((Join-Path $state.output ($Name+'.log')),$Child.Out.Result+$Child.Err.Result)
 if($p.ExitCode -ne 0) { throw ($Name+' exit '+$p.ExitCode+': '+$Child.Err.Result) }
}
function Start-Rpc($Folder) {
 $si=[Diagnostics.ProcessStartInfo]::new();$si.FileName=$state.backend;$si.Arguments='--data-dir "'+$Folder+'"';$si.UseShellExecute=$false;$si.CreateNoWindow=$true
 $si.RedirectStandardInput=$true;$si.RedirectStandardOutput=$true;$si.RedirectStandardError=$true;$si.EnvironmentVariables.Remove('DOTNET_ROOT')
 $si.StandardOutputEncoding=[Text.UTF8Encoding]::new($false)
 $script:rpc=[Diagnostics.Process]::new();$script:rpc.StartInfo=$si;$script:rpc.Start()|Out-Null;$script:rpcId=0
}
function Call-Rpc($Method,$Arguments=@{}) {
 $script:rpcId++;$bytes=[Text.Encoding]::UTF8.GetBytes((@{id=$rpcId;method=$Method;args=$Arguments}|ConvertTo-Json -Depth 100 -Compress)+"`n")
 $rpc.StandardInput.BaseStream.Write($bytes,0,$bytes.Length);$rpc.StandardInput.BaseStream.Flush()
 do { $line=$rpc.StandardOutput.ReadLine();if(!$line){throw 'Seed backend exited'};$response=$line|ConvertFrom-Json } while($response.id -ne $rpcId)
 if(!$response.ok){throw ($Method+': '+$response.error)};return $response.result
}
function Stop-Rpc { $rpc.StandardInput.Close();if(!$rpc.WaitForExit(10000)){$rpc.Kill();throw 'Seed backend did not close'};if($rpc.ExitCode -ne 0){throw 'Seed backend failed'} }
function Test-Environment($Folder,$View='team-live',$Theme='dark') {
 return @{ITOP_DATA_DIR=$Folder;ITOP_BACKEND=$state.backend;ITOP_UI_SHOT=(Join-Path $state.output 'unused.png');ITOP_UI_VIEW=$View;ITOP_UI_THEME=$Theme;GALLIUM_DRIVER='llvmpipe';LIBGL_ALWAYS_SOFTWARE='true'}
}

if($Mode -eq 'Prepare') {
 $root=Join-Path $env:LOCALAPPDATA ('ITOP-Lab\team-2026-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $root|Out-Null
 $info=Invoke-RestMethod ($PayloadBase+'/info.json');$payload=Join-Path $root 'payload';New-Item -ItemType Directory $payload|Out-Null
 foreach($file in $info.files) {
  $path=Join-Path $payload $file.name;Invoke-WebRequest -UseBasicParsing ($PayloadBase+'/'+$file.name) -OutFile $path -TimeoutSec 60
  if((Get-FileHash $path -Algorithm SHA256).Hash.ToLowerInvariant() -ne $file.sha256){throw ('Payload hash mismatch: '+$file.name)}
 }
 Expand-Archive (Join-Path $payload 'app.zip') (Join-Path $root 'app')
 Expand-Archive (Join-Path $payload 'backend-tests.zip') (Join-Path $root 'backend-tests')
 $runtime=Join-Path $root 'test-runtime';New-Item -ItemType Directory $runtime|Out-Null
 Expand-Archive (Join-Path $payload 'mesa.zip') $runtime
 Copy-Item (Join-Path $payload 'ui-tests.exe') $runtime
 $app=Join-Path $root 'app\windows-x64\IT-Organizer-Pro';Copy-Item (Join-Path $app 'IT-Organizer-Pro.exe') (Join-Path $runtime 'production.exe')
 $output=Join-Path $root 'evidence';$mailbox=Join-Path $root 'mailbox';New-Item -ItemType Directory $output,$mailbox|Out-Null
 $owner=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-team-owner-'+[guid]::NewGuid().ToString('N'))
 $member=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-team-member-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $owner,$member|Out-Null
 $state=@{root=$root;output=$output;mailbox=$mailbox;owner=$owner;member=$member;runtime=$runtime;backend=(Join-Path $app 'Organizer.Backend.exe');frontend=(Join-Path $runtime 'ui-tests.exe');info=$info}
 $reserve=[Net.Sockets.TcpListener]::new([Net.IPAddress]::Loopback,0);$reserve.Start();$port=$reserve.LocalEndpoint.Port;$reserve.Stop();$state.address='http://127.0.0.1:'+ $port+'/'
 $service=Start-Child (Join-Path $payload 'team-service.exe') ('--data-dir "'+(Join-Path $root 'service-data')+'" --urls '+$state.address+' --Logging:LogLevel:Default None')
 $state.servicePid=$service.Process.Id
 $deadline=[DateTime]::UtcNow.AddSeconds(25)
 while($true) { try { $health=Invoke-RestMethod ($state.address+'health');if($health.status -eq 'ok'){break} }catch{};if($service.Process.HasExited -or [DateTime]::UtcNow -gt $deadline){throw 'Coordinator startup failed'};Start-Sleep -Milliseconds 100 }
 try {
  Start-Rpc $owner;Call-Rpc unlock @{password='ui-test-passphrase-only';create=$true}|Out-Null
  $server=Call-Rpc save-server @{server=@{name='Gemeinsamer Windows-Testserver';host='10.0.2.2';port=$info.sshPort;user='test';protocol='SSH';project='Windows-Team-Labor'}}
  Call-Rpc generate-key @{name='Windows VM test only';serverId=$server}|Out-Null;$key=(Call-Rpc snapshot).keys[0]
  $vnc=Call-Rpc save-credential @{credential=@{name='VNC Test';serverId=$server;secret='vnc-pass'}}
  $credential=Call-Rpc save-credential @{credential=@{name='Testzugang';serverId=$server;secret='ui-team-artificial-secret'}}
  Call-Rpc save-vnc-profile @{id=$server;profile=@{transport='direct';host='10.0.2.2';port=$info.vncPort;gatewayId='';credentialId=$vnc}}|Out-Null
 }finally{if($rpc){Stop-Rpc}}
 foreach($role in @('owner','member')) {
  $config=@{role=$role;mailbox=$mailbox;output=$output;server=$server;credential=$credential;address=$state.address;bootstrap=[IO.File]::ReadAllText((Join-Path $root 'service-data\bootstrap.token'));fingerprint=$info.fingerprint}
  Save-Json (Join-Path $state[$role] 'scenario.json') $config
 }
 Save-Json (Join-Path $root 'state.json') $state
 @{stateFile=(Join-Path $root 'state.json');output=$output;publicKey=$key.publicKey;root=$root}|ConvertTo-Json -Compress
 exit
}

$state=Get-Content $StateFile -Raw|ConvertFrom-Json
if($Mode -eq 'Encoding') {
 $expected=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('R3LDvMOfZSDigqwg5ryi5a2XIPCflJE='))
 $folder=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-encoding-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $folder|Out-Null
 try {
  Start-Rpc $folder;Call-Rpc unlock @{password=$expected;create=$true}|Out-Null
  $script:rpcId++;$text='{"id":'+$rpcId+',"method":"save-server","args":{"server":{"name":"'+$expected+'","host":"192.0.2.50"}}}'+"`n"
  $bytes=[Text.Encoding]::UTF8.GetBytes($text);$split=[Array]::IndexOf($bytes,[byte]240)+1;if($split -eq 0){throw 'Expected literal four-byte UTF-8 fixture'}
  $rpc.StandardInput.BaseStream.Write($bytes,0,$split);$rpc.StandardInput.BaseStream.Flush();Start-Sleep -Milliseconds 20
  $rpc.StandardInput.BaseStream.Write($bytes,$split,$bytes.Length-$split);$rpc.StandardInput.BaseStream.Flush()
  do{$response=$rpc.StandardOutput.ReadLine()|ConvertFrom-Json}while($response.id -ne $rpcId)
  if(!$response.ok){throw 'Split UTF-8 request failed'};$server=$response.result
  $credential=Call-Rpc save-credential @{credential=@{name=$expected;username=$expected;secret=$expected;serverId=$server}}
  Call-Rpc lock|Out-Null;Call-Rpc unlock @{password=$expected}|Out-Null;$snapshot=Call-Rpc snapshot
  if($snapshot.servers[0].name -cne $expected -or $snapshot.credentials[0].username -cne $expected -or (Call-Rpc reveal-credential @{id=$credential}) -cne $expected){throw 'UTF-8 names, username or secret changed across stdio/save/reopen'}
  Save-Json (Join-Path $state.output 'encoding-result.json') @{literalUnicodeRoundTrip=$true;splitFourByteCharacter=$true;unicodePassphrase=$true;usernameAndSecretPreserved=$true;lockReopen=$true}
  'PASS Windows UTF-8 stdio: literal umlauts, euro, CJK, emoji, split bytes, passphrase and secret after reopen'
 }finally{if($rpc){Stop-Rpc};Remove-Item $folder -Recurse -Force}
}elseif($Mode -eq 'LivePrepare') {
 $folder=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-live-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $folder|Out-Null
 try {
  Start-Rpc $folder;Call-Rpc unlock @{password='ui-test-passphrase-only';create=$true}|Out-Null
  $ssh=Call-Rpc save-server @{server=@{name='Windows SSH';host='10.0.2.2';port=$state.info.sshPort;user='test';protocol='SSH'}}
  Call-Rpc generate-key @{name='Live VM only';serverId=$ssh}|Out-Null;$key=(Call-Rpc snapshot).keys[0]
  $gateway=Call-Rpc save-server @{server=@{name='Separater Gateway';host='10.0.2.2';port=$state.info.sshPort;user='test';protocol='SSH';keyId=$key.id}}
  $target=Call-Rpc save-server @{server=@{name='Desktop via Gateway';host='192.0.2.10';protocol='HTTPS'}}
  $direct=Call-Rpc save-server @{server=@{name='Desktop direkt';host='10.0.2.2';protocol='HTTPS'}}
  foreach($item in @(@($ssh,'ssh',''),@($target,'ssh',$gateway),@($direct,'direct',''))) {
   $credential=Call-Rpc save-credential @{credential=@{name='VNC VM';serverId=$item[0];secret='vnc-pass'}}
   $hostName=if($item[1] -eq 'direct'){'10.0.2.2'}else{'127.0.0.1'}
   Call-Rpc save-vnc-profile @{id=$item[0];profile=@{transport=$item[1];host=$hostName;port=$state.info.vncPort;gatewayId=$item[2];credentialId=$credential}}|Out-Null
  }
  $config=@{ssh=$ssh;gateway=$gateway;target=$target;direct=$direct;output=$state.output;document=('/tmp/itop-vim-'+[guid]::NewGuid().ToString('N'))}
  Save-Json (Join-Path $folder 'live.json') $config
  $state|Add-Member -NotePropertyName liveFolder -NotePropertyValue $folder -Force;Save-Json $StateFile $state
  @{publicKey=$key.publicKey}|ConvertTo-Json -Compress
 }finally{if($rpc){Stop-Rpc}}
}elseif($Mode -eq 'Live') {
 $folder=$state.liveFolder;$config=Get-Content (Join-Path $folder 'live.json') -Raw|ConvertFrom-Json
 try {
  Start-Rpc $folder;Call-Rpc unlock @{password='ui-test-passphrase-only'}|Out-Null
  foreach($id in @($config.ssh,$config.gateway)) {
   $scan=Call-Rpc host-scan @{id=$id};if($scan.fingerprint -ne $state.info.fingerprint){throw 'Independent fingerprint mismatch'}
   Call-Rpc host-confirm @{scanId=$scan.scanId;fingerprint=$state.info.fingerprint;confirmed=$true}|Out-Null
  }
  $backup=Join-Path $state.root 'live.itbackup';Call-Rpc backup @{path=$backup;password='vm-backup-passphrase'}|Out-Null;$before=Call-Rpc snapshot
  Call-Rpc save-server @{server=@{name='Restore probe';host='192.0.2.99'}}|Out-Null
  $preview=Call-Rpc preview-backup @{path=$backup;password='vm-backup-passphrase'}
  Call-Rpc restore-backup @{id=$preview.id;password='ui-test-passphrase-only';confirmed=$true}|Out-Null;Call-Rpc unlock @{password='ui-test-passphrase-only'}|Out-Null
  $after=Call-Rpc snapshot
  foreach($field in @('servers','keys','credentials')){if(($before.$field|ConvertTo-Json -Depth 100 -Compress) -ne ($after.$field|ConvertTo-Json -Depth 100 -Compress)){throw ('Backup mismatch '+$field)}}
 }finally{if($rpc){Stop-Rpc}}
 $environment=Test-Environment $folder 'server';$environment.ITOP_UI_LIVE_CONFIG=Join-Path $folder 'live.json'
 $child=Start-Child $state.frontend '' $environment
 try {
  Finish-Child $child 'live' 140000
  $report=Get-Content (Join-Path $state.output 'live-result.json') -Raw|ConvertFrom-Json
  if(@($report.psobject.Properties|Where-Object {$_.Value -ne $true}).Count){throw 'Live terminal/VNC failure'}
  $report|Add-Member -NotePropertyName fullBackupRestored -NotePropertyValue $true;Save-Json (Join-Path $state.output 'live-result.json') $report
  'PASS Windows real Bash, vim, htop, three VNC transports, input, resize, lifecycle and full backup restoration'
 }finally{if(!$child.Process.HasExited){$child.Process.Kill()}}
}elseif($Mode -eq 'ThemePrepare') {
 $folder=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-system-theme-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $folder|Out-Null
 try {
  Start-Rpc $folder;Call-Rpc unlock @{password='ui-test-passphrase-only';create=$true}|Out-Null
  $server=Call-Rpc save-server @{server=@{name='Farbschema-Prüfung';host='10.0.2.2';port=$state.info.sshPort;user='test';protocol='SSH'}}
  Call-Rpc generate-key @{name='Farbschema-Test';serverId=$server}|Out-Null;$key=(Call-Rpc snapshot).keys[0]
  $scan=Call-Rpc host-scan @{id=$server}
  if($scan.fingerprint -ne $state.info.fingerprint){throw 'Theme SSH fingerprint mismatch'}
  Call-Rpc host-confirm @{scanId=$scan.scanId;fingerprint=$scan.fingerprint;confirmed=$true}|Out-Null
  $credential=Call-Rpc save-credential @{credential=@{name='Farbschema VNC';serverId=$server;secret='vnc-pass'}}
  Call-Rpc save-vnc-profile @{id=$server;profile=@{transport='direct';host='10.0.2.2';port=$state.info.vncPort;gatewayId='';credentialId=$credential}}|Out-Null
 }finally{if($rpc){Stop-Rpc}}
 $state|Add-Member -NotePropertyName themeFolder -NotePropertyValue $folder -Force
 $state|Add-Member -NotePropertyName themeServer -NotePropertyValue $server -Force
 Save-Json $StateFile $state
 @{publicKey=$key.publicKey}|ConvertTo-Json -Compress
}elseif($Mode -eq 'SystemTheme') {
 $registry='HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize'
 $original=(Get-ItemProperty $registry -Name AppsUseLightTheme -ErrorAction SilentlyContinue).AppsUseLightTheme
 Add-Type -TypeDefinition 'using System;using System.Runtime.InteropServices;public class ITOPThemeBroadcast{[DllImport("user32.dll",CharSet=CharSet.Unicode)]public static extern IntPtr SendMessageTimeout(IntPtr hwnd,uint msg,IntPtr wp,string lp,uint flags,uint timeout,out IntPtr result);}'
 function Apply-Theme($Dark) {
  Set-ItemProperty $registry -Name AppsUseLightTheme -Type DWord -Value ([int](!$Dark))
  $ignored=[IntPtr]::Zero;[ITOPThemeBroadcast]::SendMessageTimeout([IntPtr]0xffff,0x1a,[IntPtr]::Zero,'ImmersiveColorSet',2,3000,[ref]$ignored)|Out-Null
 }
 function Wait-ThemeFile($Path) {
  $deadline=[DateTime]::UtcNow.AddSeconds(25)
  while(!(Test-Path $Path)){if($child.Process.HasExited -or [DateTime]::UtcNow -gt $deadline){throw ('Theme result timeout: '+[IO.Path]::GetFileName($Path))};Start-Sleep -Milliseconds 50}
 }
 $cases=@(@('system',$false,2),@('system',$true,1),@('dark',$true,2),@('light',$false,1),@('system',$true,1),@('system',$false,2))
 $config=Join-Path $state.themeFolder 'scenario.json'
 function Write-ThemeStep($Step) {
  $case=$cases[$Step]
  Save-Json ($config+'.next') @{mode='desktop';output=$state.output;server=$state.themeServer;step=$Step;preference=$case[0];dark=$case[1];portal=$case[2];openConnections=$true;last=($Step -eq ($cases.Count-1))}
  Move-Item ($config+'.next') $config -Force
 }
 try {
  Apply-Theme $false;Write-ThemeStep 0
  $environment=Test-Environment $state.themeFolder 'system-theme-live' 'system'
  $environment.ITOP_UI_SYSTEM_THEME_CONFIG=$config
  $child=Start-Child $state.frontend '' $environment;$reports=@()
  foreach($step in 0..($cases.Count-1)) {
   Write-ThemeStep $step;Wait-ThemeFile (Join-Path $state.output ('preference-'+$step+'.json'))
   Apply-Theme ($cases[$step][2] -eq 1)
   New-Item -ItemType File (Join-Path $state.output ('go-'+$step))|Out-Null
   $observed=Join-Path $state.output ('observed-'+$step+'.json');Wait-ThemeFile $observed
   if($step -le 1){Wait-ThemeFile (Join-Path $state.output ('theme-'+$step+'.png'))}
   $report=Get-Content $observed -Raw|ConvertFrom-Json
   if(@($report.psobject.Properties|Where-Object {$_.Value -ne $true}).Count){throw 'System theme assertion failed'}
   $reports+=,$report
  }
  Finish-Child $child 'system-theme-frontend' 15000
  Save-Json (Join-Path $state.output 'system-theme-result.json') $reports
  'PASS actual Windows system light/dark, personal overrides, retained draft and active SSH/VNC'
 }finally{
  if($child){
   if(!$child.Process.HasExited){$child.Process.Kill();$child.Process.WaitForExit()}
   [IO.File]::WriteAllText((Join-Path $state.output 'system-theme-frontend.log'),$child.Out.Result+$child.Err.Result)
  }
  if($null -eq $original){Remove-ItemProperty $registry -Name AppsUseLightTheme -ErrorAction SilentlyContinue}else{Apply-Theme ($original -eq 0)}
  if(Test-Path $state.themeFolder){Remove-Item $state.themeFolder -Recurse -Force}
 }
}elseif($Mode -eq 'LargeRpc') {
 $folder=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-large-rpc-'+[guid]::NewGuid().ToString('N'))
 $tests=Join-Path $state.root 'backend-tests\Organizer.Tests.exe'
 try {
  $child=Start-Child $tests ('--large-rpc-fixture "'+$folder+'"');Finish-Child $child 'large-rpc-fixture' 90000
  $seed=$child.Out.Result|ConvertFrom-Json
  if($seed.snapshotBytes -le 40000000 -or $seed.plaintextBytes -gt 40000000){throw 'Expected valid large fixture'}
  $environment=Test-Environment $folder 'large-rpc-live' 'light'
  $environment.ITOP_UI_LARGE_RPC_REPORT=Join-Path $state.output 'large-rpc-result.json'
  $child=Start-Child $state.frontend '' $environment;Finish-Child $child 'large-rpc-frontend' 160000
  $report=Get-Content $environment.ITOP_UI_LARGE_RPC_REPORT -Raw|ConvertFrom-Json
  if(@($report.psobject.Properties|Where-Object {$_.Value -ne $true}).Count){throw 'Large RPC acceptance failed'}
 }finally{if($child -and !$child.Process.HasExited){$child.Process.Kill()};if(Test-Path $folder){Remove-Item $folder -Recurse -Force}}
 $folder=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-rpc-fault-'+[guid]::NewGuid().ToString('N'))
 try {
  New-Item -ItemType Directory $folder|Out-Null
  $environment=Test-Environment $folder 'rpc-fault-live' 'dark'
  $environment.ITOP_BACKEND=$tests;$environment.ITOP_TEST_PROTOCOL_FAILURE='1'
  $environment.ITOP_UI_LARGE_RPC_REPORT=Join-Path $state.output 'fault-result.json'
  $child=Start-Child $state.frontend '' $environment;Finish-Child $child 'rpc-fault-frontend' 40000
  $report=Get-Content $environment.ITOP_UI_LARGE_RPC_REPORT -Raw|ConvertFrom-Json
  if(@($report.psobject.Properties|Where-Object {$_.Value -ne $true}).Count){throw 'RPC fault acceptance failed'}
 }finally{if($child -and !$child.Process.HasExited){$child.Process.Kill()};if(Test-Path $folder){Remove-Item $folder -Recurse -Force}}
 'PASS Windows large view, keyboard save, encrypted reopen and fatal reply cleanup'
}elseif($Mode -eq 'Team') {
 $children=@()
 try {
  foreach($role in @('owner','member')) {
   $environment=Test-Environment $state.$role 'team-live' $(if($role -eq 'owner'){'light'}else{'dark'})
   $environment.ITOP_UI_TEAM_CONFIG=Join-Path $state.$role 'scenario.json';$children+=Start-Child $state.frontend '' $environment
  }
  foreach($i in 0..1){$role=@('owner','member')[$i];Finish-Child $children[$i] $role 180000}
  $reports=@{}
  foreach($role in @('owner','member')) {
   $report=Get-Content (Join-Path $state.mailbox ($role+'-result.json')) -Raw|ConvertFrom-Json
   if(@($report.psobject.Properties|Where-Object {$_.Value -ne $true}).Count){throw ($role+' acceptance failed')};$reports[$role]=$report
  }
  Save-Json (Join-Path $state.output 'team-result.json') $reports
  'PASS two actual Windows frontends: shared workspace, conflict, SSH/VNC, timers, context switch and revocation'
 }finally{foreach($child in $children){if(!$child.Process.HasExited){$child.Process.Kill()}}}
}elseif($Mode -eq 'Tests') {
 foreach($name in @('frontend-tests.exe','Organizer.Tests.exe')) {
  $file=if($name -eq 'frontend-tests.exe'){Join-Path $state.root 'payload\frontend-tests.exe'}else{Join-Path $state.root ('backend-tests\'+$name)}
  $child=Start-Child $file '';Finish-Child $child $name 90000
  if($name -eq 'frontend-tests.exe' -and $child.Out.Result -notmatch 'test result: ok\. ([1-9][0-9]*) passed; 0 failed'){throw 'Expected successful frontend test summary'}
  $child.Out.Result
 }
}elseif($Mode -eq 'Views') {
 $cases=Get-Content (Join-Path $state.root 'payload\views.json') -Raw|ConvertFrom-Json;$reports=@{}
 foreach($case in $cases) {
  $directory=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $directory|Out-Null
  try {
   $environment=Test-Environment $directory $case.view $case.theme
   $environment.ITOP_UI_SHOT=Join-Path $state.output ($case.name+'.png');$environment.ITOP_UI_REPORT=Join-Path $state.output ($case.name+'.json')
   foreach($entry in $case.environment.psobject.Properties){$environment[$entry.Name]=[string]$entry.Value}
   $child=Start-Child $state.frontend '' $environment;Finish-Child $child $case.name 90000
   $report=Get-Content $environment.ITOP_UI_REPORT -Encoding UTF8 -Raw|ConvertFrom-Json
   if($case.keyboard){if(@($report.psobject.Properties|Where-Object {$_.Value -ne $true}).Count){throw ($case.name+' keyboard failure')}}else{
    if($report.unlocked -ne ($case.view -ne 'locked')){throw ($case.name+' unlock mismatch')}
    if($case.view -ne 'locked' -and !$report.workspacePickerVisible){throw ($case.name+' workspace picker clipped')}
    if((Get-Item $environment.ITOP_UI_SHOT).Length -lt 1000){throw ($case.name+' screenshot missing')}
    if($case.sidebar -and $case.view -eq 'server' -and (!$report.sidebarToolsVisible -or !$report.sidebarSearchVisible -or !$report.sidebarSelectionVisible)){throw ($case.name+' navigation clipped')}
   }
   $reports[$case.name]=$report;'PASS Windows native view '+$case.name
  }catch{
   # Keep the original assertion or timeout even when cleanup also fails.
   $failure=$_
   try {Remove-ViewDirectory $directory} catch {Write-Warning $_}
   throw $failure
  }
  Remove-ViewDirectory $directory
 }
 Save-Json (Join-Path $state.output 'views-result.json') $reports
}elseif($Mode -eq 'Production') {
 $folder=Join-Path ([IO.Path]::GetTempPath()) ('itop-ui-production-'+[guid]::NewGuid().ToString('N'));New-Item -ItemType Directory $folder|Out-Null
 $environment=Test-Environment $folder;foreach($key in @($environment.Keys)){if($key -like 'ITOP_UI_*'){$environment.Remove($key)}}
 $child=Start-Child (Join-Path $state.runtime 'production.exe') '' $environment
 try {
  $p=$child.Process;$deadline=[DateTime]::UtcNow.AddSeconds(20)
  do {
   $p.Refresh();if($p.HasExited){throw 'Production frontend exited during startup'}
   $backendChildren=@(Get-CimInstance Win32_Process -Filter ('ParentProcessId='+$p.Id+' AND Name=''Organizer.Backend.exe'''))
   if($p.MainWindowHandle -ne 0 -and $backendChildren.Count -eq 1){break}
   if([DateTime]::UtcNow -gt $deadline){throw 'Production frontend or backend startup timed out'}
   Start-Sleep -Milliseconds 100
  }while($true)
  if($backendChildren.Count -ne 1 -or $backendChildren[0].ExecutablePath -ne $state.backend -or !$backendChildren[0].CommandLine.Contains($folder)){throw 'Expected isolated bundled backend child'}
  # A window handle appears before the first frame on a cold software renderer.
  if(!$p.WaitForInputIdle(15000)){throw 'Production frontend did not finish starting'}
  Start-Sleep -Seconds 3
  $p.Refresh()
  if(!$p.CloseMainWindow()){throw 'Production window close rejected'};Finish-Child $child 'production' 45000
  $crt=Test-Path 'C:\Windows\System32\VCRUNTIME140.dll'
  if(Get-Process -Id $backendChildren[0].ProcessId -ErrorAction SilentlyContinue){throw 'Backend child remained after closing frontend'}
  Save-Json (Join-Path $state.output 'production-result.json') @{started=$true;bundledBackendChild=$true;gracefulClose=$true;backendExited=$true;noUiHarness=$true;softwareGpuFixture=$true;systemVisualCppRuntimePresent=$crt;os=[Environment]::OSVersion.VersionString}
  'PASS actual production Windows frontend: window, bundled backend and graceful close'
 }finally{if(!$child.Process.HasExited){$child.Process.Kill()};Remove-Item $folder -Recurse -Force}
}elseif($Mode -eq 'Finish') {
 $p=Get-Process -Id $state.servicePid -ErrorAction SilentlyContinue
 if($p -and $p.Path -eq (Join-Path $state.root 'payload\team-service.exe')){Stop-Process -Id $p.Id -Force}
 foreach($folder in @($state.owner,$state.member,$state.liveFolder,$state.themeFolder)){if($folder -and (Split-Path $folder -Leaf) -match '^itop-ui-(team-|live-|system-theme-)' -and (Test-Path $folder)){Remove-Item $folder -Recurse -Force}}
 'Test service and temporary team vaults removed'
}else{throw 'Unknown phase'}

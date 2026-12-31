# Windows UAC Acceptance Test — V2 Release Candidate

This is a manual release gate for the V2 folder command. It specifically verifies the case where a standard Windows user supplies different Administrator credentials at the UAC prompt.

## 1. Record the original user's SID

Open PowerShell as the normal user who will run CFM:

```powershell
whoami /user
```

Copy the SID shown for the current account. Keep this PowerShell session open.

## 2. Create a protected test tree

Open a separate PowerShell window **as Administrator**. Replace the SID below with the original user's SID from step 1:

```powershell
$OriginalSid = 'S-1-5-21-REPLACE-WITH-ORIGINAL-USER-SID'
$Root = 'C:\Program Files\CFM-UAC-Test'
$Input = Join-Path $Root 'Input'
$Output = Join-Path $Root 'Output'

New-Item -ItemType Directory -Force -Path $Input, $Output | Out-Null
Set-Content -LiteralPath (Join-Path $Input 'source.txt') -Value 'CFM V2 UAC acceptance test'

$Admin = '*S-1-5-32-544:(OI)(CI)(F)'
$System = '*S-1-5-18:(OI)(CI)(F)'
icacls $Root /inheritance:r /grant $Admin $System "*${OriginalSid}:(RX)"
icacls $Input /inheritance:r /grant $Admin $System
icacls $Output /inheritance:r /grant $Admin $System "*${OriginalSid}:(RX)"
```

The original user can traverse the test root and output directory but cannot read the input tree or write into the output directory. Administrators and SYSTEM retain full control.

## 3. Test UAC acceptance with alternate Administrator credentials

Return to the original user's PowerShell session. Extract the V2 validation ZIP to a normal writable location, then run:

```powershell
.\cypherfuckme.exe folder 'C:\Program Files\CFM-UAC-Test\Input' --output 'C:\Program Files\CFM-UAC-Test\Output\accepted'
```

At the UAC prompt, provide credentials for an Administrator account if Windows requests them.

Expected:
- CFM requests elevation; it does not elevate silently.
- Folder processing completes and writes exactly one `.cypherfuckme` file.
- The result is readable by the original user after the elevated child exits.
- The result ACL grants the original user's SID read/write/delete and Everyone read-only access.
- The original source file remains unchanged.

Verify from the original user's PowerShell session:

```powershell
$Result = 'C:\Program Files\CFM-UAC-Test\Output\accepted.cypherfuckme'
Get-Content -LiteralPath $Result
icacls $Result
```

In the ACL output, confirm the original SID has `(R,W,D)` and `*S-1-1-0` (Everyone) has `(R)`. The command used to grant the original SID is `(GR,GW,DE)`; `icacls` displays the resulting rights as `(R,W,D)`.

## 4. Test UAC refusal

Still as the original user, run the command again with a different output name:

```powershell
.\cypherfuckme.exe folder 'C:\Program Files\CFM-UAC-Test\Input' --output 'C:\Program Files\CFM-UAC-Test\Output\refused'
```

Cancel the UAC prompt.

Expected:
- CFM exits immediately with code 1.
- No Retry prompt appears.
- No `refused.cypherfuckme` file is created.

Verify:

```powershell
$LASTEXITCODE
Test-Path 'C:\Program Files\CFM-UAC-Test\Output\refused.cypherfuckme'
```

Expected output: exit code `1`, then `False`.

## 5. Cleanup

After both tests pass, open PowerShell as Administrator and run:

```powershell
Remove-Item -LiteralPath 'C:\Program Files\CFM-UAC-Test' -Recurse -Force
```

Do not mark the V2 release gate complete until both UAC acceptance and refusal pass.

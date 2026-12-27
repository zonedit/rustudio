# Dot-source this script before running Cargo from PowerShell.
$ErrorActionPreference = 'Stop'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (!(Test-Path -LiteralPath $vswhere)) {
    throw 'Visual Studio Installer was not found. Install the C++ Build Tools and Windows SDK.'
}
$installation = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (!$installation) {
    throw 'The MSVC x64 C++ toolset was not found.'
}
$developerCommand = Join-Path $installation 'Common7\Tools\VsDevCmd.bat'
$variables = & $env:ComSpec /d /s /c "call `"$developerCommand`" -no_logo -arch=x64 -host_arch=x64 >nul && set"
if ($LASTEXITCODE -ne 0) { throw 'Visual Studio developer environment initialization failed.' }
foreach ($line in $variables) {
    if ($line -match '^([^=]+)=(.*)$') {
        [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], 'Process')
    }
}
if (!(Get-Command link.exe -ErrorAction SilentlyContinue)) {
    throw 'MSVC link.exe is unavailable after environment initialization.'
}

#Requires -Version 5.1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'immersive_qa.bootstrap.ps1')

$binding = Get-ImmersiveQaProjectBinding
$script = Join-Path $binding.ImmersiveQaRoot 'bugs\tools\qa_close_session.ps1'
if (-not (Test-Path -LiteralPath $script)) {
    Write-Error "Immersive_QA not found at $($binding.ImmersiveQaRoot)"
    exit 1
}

& $script -RepoRoot $binding.GameRoot @args
exit $LASTEXITCODE
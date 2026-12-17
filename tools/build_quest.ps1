#Requires -Version 5.1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'immersive_qa.bootstrap.ps1')

$binding = Get-ImmersiveQaProjectBinding

if (-not (Test-Path -LiteralPath $binding.ProjectConfig)) {
    Write-Error "Missing $($binding.ProjectConfig) — run templates/Install-GameRepoTools.ps1 or copy config/project.example.ps1 here"
    exit 1
}
$buildScript = Join-Path $binding.ImmersiveQaRoot 'build\build_quest.ps1'
if (-not (Test-Path -LiteralPath $buildScript)) {
    Write-Error "Immersive_QA not found at $($binding.ImmersiveQaRoot) — fix immersive_qa.repo.local.ps1"
    exit 1
}

& $buildScript -ProjectConfig $binding.ProjectConfig -GameRoot $binding.GameRoot @args
exit $LASTEXITCODE
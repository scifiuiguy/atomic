#Requires -Version 5.1
# Runtime helper (dot-sourced by wrappers in this folder). Not a one-time setup wizard.
# First-time setup: run ../Install-GameRepoTools.ps1 or copy this folder from Immersive_QA/templates/game_tools.
$ErrorActionPreference = 'Stop'

function Get-ImmersiveQaProjectBinding {
    $toolsDir = $PSScriptRoot
    $gameRoot = (Split-Path $toolsDir -Parent).TrimEnd('\')
    $projectConfig = Join-Path $toolsDir 'immersive_qa.project.local.ps1'

    $immersiveQaRoot = $null
    $repoLocal = Join-Path $toolsDir 'immersive_qa.repo.local.ps1'
    if (Test-Path -LiteralPath $repoLocal) {
        $script:ImmersiveQaRepoRoot = $null
        . $repoLocal
        if ($script:ImmersiveQaRepoRoot -and $script:ImmersiveQaRepoRoot.Trim()) {
            $immersiveQaRoot = $script:ImmersiveQaRepoRoot.Trim().TrimEnd('\')
        }
    }
    if (-not $immersiveQaRoot) {
        $sibling = Join-Path $gameRoot 'Immersive_QA'
        if (Test-Path -LiteralPath $sibling) {
            $immersiveQaRoot = $sibling
        }
    }

    return [pscustomobject]@{
        GameRoot        = $gameRoot
        ProjectConfig   = $projectConfig
        ImmersiveQaRoot = $immersiveQaRoot
    }
}
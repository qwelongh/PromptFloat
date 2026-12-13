param(
    [Parameter(Mandatory = $true)]
    [string]$Tag,
    [string]$Repo = "qwelongh/PromptFloat",
    [string]$Branch = "main"
)

$ErrorActionPreference = "Stop"

Write-Host "Creating an annotated tag $Tag on origin/$Branch ..."
& git fetch origin $Branch
& git tag -f -a $Tag -m "PromptFloat $Tag" (git rev-parse "origin/$Branch")
& git push --force origin "refs/tags/$Tag"

Write-Host "Tag pushed. The Release workflow will build the installer and portable ZIP and publish:"
Write-Host "  https://github.com/$Repo/releases/tag/$Tag"

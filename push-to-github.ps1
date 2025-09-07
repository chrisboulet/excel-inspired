# Script to push to GitHub from PowerShell

param(
    [Parameter(Mandatory=$true)]
    [string]$Username,
    
    [Parameter(Mandatory=$false)]
    [string]$RepoName = "excel-clone-rust"
)

Write-Host "Configuring GitHub remote..." -ForegroundColor Green

# Set the remote origin
$repoUrl = "https://github.com/$Username/$RepoName.git"
git remote add origin $repoUrl

Write-Host "Remote set to: $repoUrl" -ForegroundColor Cyan

# Rename branch to main if needed
git branch -M main

# Push to GitHub
Write-Host "Pushing to GitHub..." -ForegroundColor Yellow
git push -u origin main

Write-Host "Successfully pushed to GitHub!" -ForegroundColor Green
Write-Host "Your repository is available at: https://github.com/$Username/$RepoName" -ForegroundColor Cyan
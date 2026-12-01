# Fix Navigation Link Issues
# This script prevents double slashes and other path issues in generated HTML files
# Run this after generating or updating HTML files
# Usage: .\scripts\fix-nav-links.ps1

$distDir = "frontend\dist"
$issues = @()

# Patterns to fix
$patterns = @(
    @{
        "find" = '"/en//';
        "replace" = '"/en/';
        "description" = "English double slashes"
    },
    @{
        "find" = '"/es//';
        "replace" = '"/es/';
        "description" = "Spanish double slashes"
    },
    @{
        "find" = '"/fr//';
        "replace" = '"/fr/';
        "description" = "French double slashes"
    },
    @{
        "find" = 'href=""//';
        "replace" = 'href=""/';
        "description" = "Generic double slashes at start of path"
    }
)

Write-Host "🔍 Scanning $distDir for navigation link issues..." -ForegroundColor Cyan

# Find all HTML files
$htmlFiles = Get-ChildItem -Path $distDir -Filter "*.html" -Recurse

$fixedCount = 0
foreach ($file in $htmlFiles) {
    $content = Get-Content -Path $file.FullName -Raw
    $originalContent = $content
    
    # Apply all patterns
    foreach ($pattern in $patterns) {
        if ($content -contains $pattern.find) {
            $content = $content -replace [regex]::Escape($pattern.find), $pattern.replace
        }
    }
    
    # Write back if changed
    if ($content -ne $originalContent) {
        Set-Content -Path $file.FullName -Value $content -NoNewline -Encoding UTF8
        $fixedCount++
        Write-Host "✓ Fixed: $($file.FullName.Replace($distDir, 'dist'))" -ForegroundColor Green
    }
}

Write-Host "`n✅ Fixed $fixedCount files" -ForegroundColor Green

# Verify no double slashes remain
Write-Host "`n🔍 Verification scan..." -ForegroundColor Cyan
$stillHasIssues = 0
foreach ($file in $htmlFiles) {
    $content = Get-Content -Path $file.FullName -Raw
    if ($content -match '"/[a-z]+//|href=""//') {
        $stillHasIssues++
        Write-Host "⚠️  Still has issues: $($file.FullName.Replace($distDir, 'dist'))" -ForegroundColor Yellow
    }
}

if ($stillHasIssues -eq 0) {
    Write-Host "✅ No double slash issues found!" -ForegroundColor Green
} else {
    Write-Host "⚠️  Found $stillHasIssues files with remaining issues" -ForegroundColor Yellow
}

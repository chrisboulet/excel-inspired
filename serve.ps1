# Simple HTTP server for Windows PowerShell

$port = 8000

Write-Host "Starting web server on http://localhost:$port" -ForegroundColor Green
Write-Host "Press Ctrl+C to stop" -ForegroundColor Yellow

# Try Python first
try {
    python --version | Out-Null
    Write-Host "Using Python HTTP server..." -ForegroundColor Cyan
    python -m http.server $port
} catch {
    # Fallback to PowerShell built-in server (Windows 10+)
    Write-Host "Python not found, using PowerShell server..." -ForegroundColor Cyan
    
    $http = [System.Net.HttpListener]::new()
    $http.Prefixes.Add("http://localhost:$port/")
    $http.Start()
    
    Write-Host "Server running at http://localhost:$port/" -ForegroundColor Green
    
    try {
        while ($http.IsListening) {
            $context = $http.GetContext()
            $request = $context.Request
            $response = $context.Response
            
            $path = if ($request.Url.LocalPath -eq '/') { '/index.html' } else { $request.Url.LocalPath }
            $filepath = Join-Path $PWD $path.TrimStart('/')
            
            if (Test-Path $filepath -PathType Leaf) {
                $content = [System.IO.File]::ReadAllBytes($filepath)
                $response.ContentType = switch -Regex ($filepath) {
                    '\.html$' { 'text/html' }
                    '\.css$' { 'text/css' }
                    '\.js$' { 'application/javascript' }
                    '\.wasm$' { 'application/wasm' }
                    default { 'application/octet-stream' }
                }
                $response.OutputStream.Write($content, 0, $content.Length)
            } else {
                $response.StatusCode = 404
            }
            $response.Close()
        }
    } finally {
        $http.Stop()
    }
}
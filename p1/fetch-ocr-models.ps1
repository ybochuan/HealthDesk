# Downloads the pinned PP-OCRv5 Mobile models into p1/core/models (ignored by git).
# The build embeds these files; nothing is downloaded at runtime.
$ErrorActionPreference = 'Stop'
$dir = Join-Path $PSScriptRoot 'core\models'
New-Item -ItemType Directory -Force $dir | Out-Null
$files = @(
    @{ name = 'ch_PP-OCRv5_det_mobile.onnx'; sha256 = '4d97c44a20d30a81aad087d6a396b08f786c4635742afc391f6621f5c6ae78ae'; url = 'https://www.modelscope.cn/models/RapidAI/RapidOCR/resolve/v3.10.0/onnx/PP-OCRv5/det/ch_PP-OCRv5_det_mobile.onnx' },
    @{ name = 'ch_PP-OCRv5_rec_mobile.onnx'; sha256 = '5825fc7ebf84ae7a412be049820b4d86d77620f204a041697b0494669b1742c5'; url = 'https://www.modelscope.cn/models/RapidAI/RapidOCR/resolve/v3.10.0/onnx/PP-OCRv5/rec/ch_PP-OCRv5_rec_mobile.onnx' },
    @{ name = 'ch_ppocr_mobile_v2.0_cls_mobile.onnx'; sha256 = 'e47acedf663230f8863ff1ab0e64dd2d82b838fceb5957146dab185a89d6215c'; url = 'https://www.modelscope.cn/models/RapidAI/RapidOCR/resolve/v3.10.0/onnx/PP-OCRv4/cls/ch_ppocr_mobile_v2.0_cls_mobile.onnx' },
    @{ name = 'ppocrv5_dict.txt'; sha256 = 'd1979e9f794c464c0d2e0b70a7fe14dd978e9dc644c0e71f14158cdf8342af1b'; url = 'https://www.modelscope.cn/models/RapidAI/RapidOCR/resolve/v3.9.0/paddle/PP-OCRv5/rec/ch_PP-OCRv5_rec_server/ppocrv5_dict.txt' }
)
foreach ($f in $files) {
    $path = Join-Path $dir $f.name
    $ok = (Test-Path $path) -and ((Get-FileHash $path -Algorithm SHA256).Hash.ToLower() -eq $f.sha256)
    if (-not $ok) {
        Write-Host "Downloading $($f.name)"
        Invoke-WebRequest -Uri $f.url -OutFile $path -UseBasicParsing
        if ((Get-FileHash $path -Algorithm SHA256).Hash.ToLower() -ne $f.sha256) {
            Remove-Item $path -Force
            throw "Checksum mismatch for $($f.name)"
        }
    }
    Write-Host "OK $($f.name) $((Get-Item $path).Length) bytes"
}

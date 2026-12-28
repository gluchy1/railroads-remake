# Puts a picture into a finished Windows program as its icon, in every size Windows asks for, and the name and version
# that Windows shows in its properties. It needs nothing that is not part of Windows, and stops when they are not in the
# program afterwards.
param([Parameter(Mandatory)][string]$Program, [Parameter(Mandatory)][string]$Picture,
    [Parameter(Mandatory)][string]$Title, [Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
$sizes = 16, 24, 32, 48, 64, 128, 256
$Program = (Resolve-Path -LiteralPath $Program).ProviderPath
$Picture = (Resolve-Path -LiteralPath $Picture).ProviderPath
Add-Type -AssemblyName System.Drawing
Add-Type -Namespace Win -Name Api -MemberDefinition @'
[DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)] public static extern IntPtr BeginUpdateResourceW(string file, bool deleteOld);
[DllImport("kernel32", SetLastError = true)] public static extern bool UpdateResourceW(IntPtr file, IntPtr type, IntPtr name, ushort language, byte[] data, int size);
[DllImport("kernel32", SetLastError = true)] public static extern bool EndUpdateResourceW(IntPtr file, bool discard);
[DllImport("kernel32", CharSet = CharSet.Unicode, SetLastError = true)] public static extern IntPtr LoadLibraryExW(string file, IntPtr zero, uint flags);
[DllImport("kernel32", SetLastError = true)] public static extern IntPtr FindResourceW(IntPtr module, IntPtr name, IntPtr type);
[DllImport("kernel32", SetLastError = true)] public static extern int SizeofResource(IntPtr module, IntPtr resource);
[DllImport("kernel32")] public static extern bool FreeLibrary(IntPtr module);
'@
function Confirm-Call($ok, $what) {
    $why = [Runtime.InteropServices.Marshal]::GetLastWin32Error()
    if ([long]$ok -eq 0) { throw "$what failed: error $why" }
}

# the picture without the empty border that macOS wants around it
$whole = New-Object Drawing.Bitmap $Picture
$left = $whole.Width; $top = $whole.Height; $right = -1; $bottom = -1
for ($y = 0; $y -lt $whole.Height; $y++) {
    for ($x = 0; $x -lt $whole.Width; $x++) {
        if ($whole.GetPixel($x, $y).A -gt 127) {
            $left = [Math]::Min($left, $x); $right = [Math]::Max($right, $x)
            $top = [Math]::Min($top, $y); $bottom = [Math]::Max($bottom, $y)
        }
    }
}
if ($right -lt 0) { throw "$Picture is empty" }

$images = foreach ($n in $sizes) {
    $small = New-Object Drawing.Bitmap $n, $n, ([Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $pen = [Drawing.Graphics]::FromImage($small)
    $pen.InterpolationMode = 'HighQualityBicubic'; $pen.PixelOffsetMode = 'HighQuality'; $pen.CompositingQuality = 'HighQuality'
    $edges = New-Object Drawing.Imaging.ImageAttributes
    $edges.SetWrapMode('TileFlipXY')
    $to = New-Object Drawing.Rectangle 0, 0, $n, $n
    $pen.DrawImage($whole, $to, $left, $top, ($right - $left + 1), ($bottom - $top + 1), 'Pixel', $edges)
    $pen.Dispose()
    $out = New-Object IO.MemoryStream
    if ($n -eq 256) {
        $small.Save($out, [Drawing.Imaging.ImageFormat]::Png)
    } else {
        # a bitmap without its file header, from the bottom up, and a mask that hides nothing
        $w = New-Object IO.BinaryWriter $out
        $w.Write([int]40); $w.Write([int]$n); $w.Write([int](2 * $n)); $w.Write([int16]1); $w.Write([int16]32)
        1..6 | ForEach-Object { $w.Write([int]0) }
        for ($y = $n - 1; $y -ge 0; $y--) { for ($x = 0; $x -lt $n; $x++) { $w.Write($small.GetPixel($x, $y).ToArgb()) } }
        $w.Write((New-Object byte[] ([int]([Math]::Ceiling($n / 32) * 4 * $n))))
        $w.Flush()
    }
    $small.Dispose()
    , $out.ToArray()
}
$whole.Dispose()

# the list of the sizes, then every size under its number
$list = New-Object IO.MemoryStream
$w = New-Object IO.BinaryWriter $list
$w.Write([int16]0); $w.Write([int16]1); $w.Write([int16]$sizes.Count)
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $side = [byte]($sizes[$i] % 256)
    $w.Write($side); $w.Write($side); $w.Write([int16]0); $w.Write([int16]1); $w.Write([int16]32)
    $w.Write([int]$images[$i].Length); $w.Write([int16]($i + 1))
}
$w.Flush()

# the name and version; 0.2.0-next.3 has the number 0.2.0.3
if ($Version -notmatch '^(\d+)\.(\d+)\.(\d+)(?:-[a-z]+\.(\d+))?$') { throw "Unknown form of version: $Version" }
$numbers = [int]$Matches[1], [int]$Matches[2], [int]$Matches[3], [int]$Matches[4]
$texts = [ordered]@{ FileDescription = $Title; FileVersion = $numbers -join '.'; ProductName = $Title; ProductVersion = $Version }
# one block: its length, the length and kind of its value, its name, the value and the blocks inside, all in steps of 4
function New-Block([string]$name, [byte[]]$value, [int]$length, [int]$kind, [byte[][]]$inside) {
    $out = New-Object IO.MemoryStream
    $w = New-Object IO.BinaryWriter $out
    $w.Write([int16]0); $w.Write([int16]$length); $w.Write([int16]$kind)
    $w.Write([Text.Encoding]::Unicode.GetBytes("$name`0"))
    foreach ($part in @(, $value) + $inside) {
        while ($out.Length % 4) { $w.Write([byte]0) }
        if ($part) { $w.Write($part) }
    }
    $out.Position = 0; $w.Write([int16]$out.Length); $w.Flush()
    , $out.ToArray()
}
$strings = foreach ($key in $texts.Keys) {
    , (New-Block $key ([Text.Encoding]::Unicode.GetBytes("$($texts[$key])`0")) ($texts[$key].Length + 1) 1 @())
}
$table = New-Block '040904B0' $null 0 1 $strings
$language = New-Block 'Translation' ([byte[]](9, 4, 0xB0, 4)) 4 0 @()
$both = [int](65536 * $numbers[0] + $numbers[1]), [int](65536 * $numbers[2] + $numbers[3])
# signature, layout, file and product version, no flags, a Windows program
$fixed = [byte[]](@(0xBD, 0x04, 0xEF, 0xFE) + @((@(0x10000) + $both + $both + @(0x3F, 0, 0x40004, 1, 0, 0, 0)) | ForEach-Object { [BitConverter]::GetBytes([int]$_) }))
$about = New-Block 'VS_VERSION_INFO' $fixed $fixed.Length 0 @((New-Block 'StringFileInfo' $null 0 1 @(, $table)), (New-Block 'VarFileInfo' $null 0 1 @(, $language)))

$icon = [IntPtr]3; $group = [IntPtr]14
$file = [Win.Api]::BeginUpdateResourceW($Program, $false)
Confirm-Call $file 'Opening the program'
for ($i = 0; $i -lt $sizes.Count; $i++) {
    Confirm-Call ([Win.Api]::UpdateResourceW($file, $icon, [IntPtr]($i + 1), 0, $images[$i], $images[$i].Length)) "Adding size $($sizes[$i])"
}
Confirm-Call ([Win.Api]::UpdateResourceW($file, $group, [IntPtr]1, 0, $list.ToArray(), [int]$list.Length)) 'Adding the list of sizes'
Confirm-Call ([Win.Api]::UpdateResourceW($file, [IntPtr]16, [IntPtr]1, 0x409, $about, $about.Length)) 'Adding the name and version'
Confirm-Call ([Win.Api]::EndUpdateResourceW($file, $false)) 'Writing the program'

$module = [Win.Api]::LoadLibraryExW($Program, [IntPtr]::Zero, 2)
Confirm-Call $module 'Reading the program again'
$found = [Win.Api]::FindResourceW($module, [IntPtr]1, $group)
Confirm-Call $found 'Finding the icon'
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $one = [Win.Api]::FindResourceW($module, [IntPtr]($i + 1), $icon)
    Confirm-Call $one "Finding size $($sizes[$i])"
    if ([Win.Api]::SizeofResource($module, $one) -ne $images[$i].Length) { throw "Size $($sizes[$i]) is not whole" }
}
[void][Win.Api]::FreeLibrary($module)
$read = [Diagnostics.FileVersionInfo]::GetVersionInfo($Program)
foreach ($key in $texts.Keys) { if ($read.$key -ne $texts[$key]) { throw "$key is '$($read.$key)', not '$($texts[$key])'" } }
$number = $read.FileMajorPart, $read.FileMinorPart, $read.FileBuildPart, $read.FilePrivatePart -join '.'
if ($number -ne $texts.FileVersion) { throw "The number of the version is $number, not $($texts.FileVersion)" }
"$([IO.Path]::GetFileName($Program)) is $Title $Version, with an icon of $($sizes -join ', ')"

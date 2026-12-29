Add-Type -AssemblyName System.Drawing
$buf = [IO.MemoryStream]::new()
$ico = [IO.BinaryWriter]::new($buf)
$sizes = 16,20,24,32,40,48,64,128,256
$ico.Write([uint16]0)
$ico.Write([uint16]1)
$ico.Write([uint16]$sizes.Count)
$images = @()
$offset = 6+16*$sizes.Count
foreach ($size in $sizes){
 $map = [Drawing.Bitmap]::new($size,$size)
 $g = [Drawing.Graphics]::FromImage($map)
 $g.SmoothingMode='AntiAlias'
 $g.PixelOffsetMode='Half'
 $s = $size/32
 $g.ScaleTransform($s,$s)
 $rect = [Drawing.Drawing2D.GraphicsPath]::new()
 $rect.AddArc(0,0,16,16,180,90)
 $rect.AddArc(16,0,16,16,270,90)
 $rect.AddArc(16,16,16,16,0,90)
 $rect.AddArc(0,16,16,16,90,90)
 $rect.CloseFigure()
 $accent=[Drawing.ColorTranslator]::FromHtml('#FF8850')
 $ink=[Drawing.ColorTranslator]::FromHtml('#21160F')
 $g.FillPath([Drawing.SolidBrush]::new($accent),$rect)
 $pen=[Drawing.Pen]::new($ink,2.6)
 $pen.StartCap=$pen.EndCap='Round'
 foreach($x in 12,20){
  $y=if($x -eq 12){11}else{21}
  if($size -le 20){$y=([Math]::Floor($y*$s)+0.5)/$s}
  $g.DrawLine($pen,[single]7,[single]$y,[single]25,[single]$y)
  $g.FillEllipse([Drawing.SolidBrush]::new($ink),[single]($x-4),[single]($y-4),[single]8,[single]8)
  if($size -ge 24){$g.DrawLine([Drawing.Pen]::new($accent,1.6),[single]$x,[single]($y-1),[single]$x,[single]($y+1))}
 }
 $bytes=[IO.MemoryStream]::new()
 $map.Save($bytes,[Drawing.Imaging.ImageFormat]::Png)
 $images+=,($bytes.ToArray())
 $ico.Write([byte]($size%256))
 $ico.Write([byte]($size%256))
 $ico.Write([uint16]0)
 $ico.Write([uint16]1)
 $ico.Write([uint16]32)
 $ico.Write([int]$bytes.Length)
 $ico.Write([int]$offset)
 $offset+=$bytes.Length
 $g.Dispose()
 $map.Dispose()
}
foreach($png in $images){$ico.Write([byte[]]$png)}
[IO.File]::WriteAllBytes("$PSScriptRoot/../assets/brand/rustdeck.ico",$buf.ToArray())

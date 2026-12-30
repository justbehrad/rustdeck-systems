# Walks every direct control through the real console, the way a person would: find it by its title
# in both languages, read it, review a change, apply it, read it again, undo it and compare.
# A control that needs a separate confirmation has to refuse, because nobody can answer here.
# It changes real settings for a moment. Only run it on a disposable Windows account or machine.
# Run from the repository root after cargo build --workspace --release --locked.
param([string]$Only='',[switch]$SkipSearch)
$ErrorActionPreference='Stop'
if($env:RUSTDECK_DISPOSABLE_ACCOUNT -ne 'yes'){throw 'Set RUSTDECK_DISPOSABLE_ACCOUNT=yes on a disposable account first.'}
$exe=(Get-Item 'target/release/rustdeck-console.exe').FullName
$data=Join-Path ([IO.Path]::GetTempPath()) ('rustdeck-'+[guid]::NewGuid().ToString('N'))
[void](New-Item $data -ItemType Directory)
$old=$env:LOCALAPPDATA;$env:LOCALAPPDATA=$data
[Console]::OutputEncoding=[Text.Encoding]::UTF8
function Deck{
 $text=(& $exe @args --json 2>&1|Out-String).Trim();$script:code=$LASTEXITCODE
 try{$text|ConvertFrom-Json}catch{throw "No JSON from: $args"}
}
function Same($a,$b){(ConvertTo-Json $a -Compress -Depth 6) -ceq (ConvertTo-Json $b -Compress -Depth 6)}
# Another valid value that is harmless for a moment. Times stay far from "now".
function Other($input_,$value){
 switch($input_.type){
  'boolean'{return (!$value).ToString().ToLower()}
  'choice'{return [string](($value+1)%$input_.options.Count)}
  'integer_or_page'{if($value.mode -eq 'page'){return '3'};return [string]$(if($value.count -eq 3){4}else{3})}
  default{
   $candidates=if($input_.max -ge 3600){1800,3600}else{($value+1),($value-1)}
   return [string]($candidates|Where-Object{$_ -ge $input_.min -and $_ -le $input_.max -and $_ -ne $value}|Select-Object -First 1)
  }
 }
}
$failed=[Collections.Generic.List[string]]::new();$count=@{changed=0;refused=0;confirm=0;unavailable=0;found=0}
try{
 $controls=@(Deck controls|Where-Object{$_.id -like "$Only*"});$persian=@(Deck controls --fa)
 foreach($c in $controls){
  $id=$c.id
  if(!$SkipSearch){
   foreach($title in $c.title,($persian|Where-Object id -eq $id).title){
    if(@(Deck search $title|Select-Object -First 5 -ExpandProperty id) -contains $id){$count.found++}else{$failed.Add("$id is not found by its title '$title'")}
   }
  }
  $before=Deck get $id
  if($code){if($code -eq 3){$count.unavailable++}else{$failed.Add("$id reads with exit code $code")};continue}
  $value=Other $c.input $before.value
  $plan=Deck set $id $value
  if($code -or $plan.applied -or !$plan.dryRun -or !(Same $plan.review.changes[0].current $before.value)){$failed.Add("$id has no clean review");continue}
  if(!(Same (Deck get $id).raw $before.raw)){$failed.Add("$id changed during a review");continue}
  $done=Deck set $id $value --apply
  if($plan.review.requiresConfirmation){
   if($code -eq 4 -and (Same (Deck get $id).raw $before.raw)){$count.confirm++}else{$failed.Add("$id was not held back for a confirmation")}
   continue
  }
  if($code -eq 3 -and (Same (Deck get $id).raw $before.raw)){$count.refused++;continue}
  if($code -or $done.run.status -ne 'verified'){$failed.Add("$id = $value ended with exit code $code, $($done.run.items[0].error)$($done.error)");continue}
  if(!(Same (Deck get $id).value $plan.review.changes[0].requested)){$failed.Add("$id reads differently after the change")}
  $undone=Deck undo $done.run.id --apply
  if($code -or !(Same (Deck get $id).raw $before.raw)){$failed.Add("$id was not restored, exit code $code $($undone.error)")}else{$count.changed++}
 }
 [void](Deck set mouse.speed 999);if($code -ne 2){$failed.Add('An invalid value was not refused.')}
 [void](Deck get no.such.control);if($code -ne 2){$failed.Add('An unknown control was not refused.')}
 $history=@(Deck history);$open=@($history|Where-Object status -ne 'verified')
 "$($controls.Count) controls: $($count.changed) changed and undone, $($count.refused) refused unchanged, $($count.confirm) held back for a confirmation, $($count.unavailable) unavailable here, $($count.found) titles found, $($history.Count) history entries, $($open.Count) of them not verified, $($failed.Count) failed"
}finally{$env:LOCALAPPDATA=$old;Remove-Item -LiteralPath $data -Recurse -Force -ErrorAction SilentlyContinue}
$failed
if($failed.Count){exit 1}

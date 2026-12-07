# Met à jour le board Hermes après une révision des cartes, SANS dupliquer (reprise du script CPS1) :
# create (même clé d'idempotence) rend l'id existant ou crée les nouvelles cartes ; edit remplace titre et corps à partir de -From ;
# link ajoute les dépendances manquantes.
param([string]$Root = "H:\__Emulator__\PuceArcade_Bad_Dudes", [string]$Assignee = "rust-dev", [string]$BoardSlug = "baddudes",
      [string]$Model = "Qwen4-35B-A3B", [string]$Provider = "custom:local-(127.0.0.1:8080)",
      [string]$KeyPrefix = "pucearcade-baddudes", [string]$From = "T000", [string]$To = "")
$ErrorActionPreference = "Continue"
# Windows PowerShell 5.1 n'échappe pas les guillemets des arguments passés à un exécutable. PowerShell 7.3+ le fait.
function Esc([string]$s) { if ($PSVersionTable.PSVersion.Major -lt 7) { $s -replace '(\\*)"', '$1$1\"' } else { $s } }
& hermes kanban boards switch $BoardSlug | Out-Null
$cards = Get-Content "$Root\tasks\board.json" -Raw -Encoding UTF8 | ConvertFrom-Json
$ids = @{}; $active = $false
foreach ($t in $cards) {
  if ($t.id -eq $From) { $active = $true }
  $a = @("kanban","create",$t.title,"--body-file","$Root\$($t.file)","--idempotency-key","$KeyPrefix-$($t.id)","--workspace","dir:$Root","--tenant",$BoardSlug,"--assignee",$Assignee,"--json")
  # modèle local de chaque carte (vide : modèle du profil)
  if ($Model) { $a += @("--model",$Model); if ($Provider) { $a += @("--provider",$Provider) } }
  foreach ($d in $t.deps) { if ($ids.ContainsKey($d)) { $a += @("--parent",$ids[$d]) } }
  $raw = & hermes @a
  try { $out = $raw | ConvertFrom-Json } catch { Write-Host "ERREUR $($t.id) : $raw"; exit 1 }
  $id = if ($out.task_id) { $out.task_id } else { $out.id }
  if (-not $id) { Write-Host "ERREUR $($t.id) : pas d'id dans $raw"; exit 1 }
  $ids[$t.id] = $id
  if (-not $active -or $t.status -eq "done") { continue }
  # cartes déjà créées : create ne change pas leur modèle, set-model le fixe (--provider AVANT les positionnels)
  if ($Model) { if ($Provider) { & hermes kanban set-model --provider $Provider $id $Model | Out-Null } else { & hermes kanban set-model $id $Model | Out-Null } }
  $body = Get-Content "$Root\$($t.file)" -Raw -Encoding UTF8
  & hermes kanban edit $id --title (Esc $t.title) --body (Esc $body) | Out-Null
  foreach ($d in $t.deps) { if ($ids.ContainsKey($d)) { & hermes kanban link $ids[$d] $id 2>&1 | Out-Null } }
  Write-Host "$($t.id) -> $id (mis à jour)"
  if ($To -and $t.id -eq $To) { break }
}
Write-Host "Synchronisation terminée."

Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$form = [System.Windows.Forms.Form]::new()
$form.Text = 'BATCH-01 harmless test window'
$form.Size = [System.Drawing.Size]::new(720,420)
$form.StartPosition = 'CenterScreen'
$form.BackColor = [System.Drawing.Color]::FromArgb(36,40,48)
$label = [System.Windows.Forms.Label]::new()
$label.Dock = 'Fill'
$label.TextAlign = 'MiddleCenter'
$label.ForeColor = [System.Drawing.Color]::White
$label.Font = [System.Drawing.Font]::new('Segoe UI',18)
$label.Text = 'Harmless test surface`r`nUse to inspect overlay focus and hit-testing.'
$form.Controls.Add($label)
[void]$form.ShowDialog()

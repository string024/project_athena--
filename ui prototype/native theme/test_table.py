import re

D = "[#6c7086]"
R = "[/]"
H = "[#b4befe]"

expected = [14, 9, 9, 15, 13, 12]

border_top = f"{D}╭──────────────┬─────────┬─────────┬───────────────┬─────────────┬────────────╮{R}"
header     = f"{D}│{R}{H} Language     {R}{D}│{R}{H}  Level  {R}{D}│{R}{H}   XP    {R}{D}│{R}{H} Unique Topics {R}{D}│{R}{H}  Questions  {R}{D}│{R}{H}  Accuracy  {R}{D}│{R}"
border_mid = f"{D}├──────────────┼─────────┼─────────┼───────────────┼─────────────┼────────────┤{R}"

rows = [
    f"{D}│{R}[#a6e3a1] Python       {R}{D}│{R}[#f9e2af]    0    {R}{D}│{R}[#f9e2af]   882   {R}{D}│{R}[#cdd6f4]       3       {R}{D}│{R}[#cdd6f4]      9      {R}{D}│{R}[#a6e3a1]   77.8%    {R}{D}│{R}",
    f"{D}│{R}[#f9e2af] JavaScript   {R}{D}│{R}[#f9e2af]    0    {R}{D}│{R}[#f9e2af]    0    {R}{D}│{R}[#cdd6f4]       0       {R}{D}│{R}[#cdd6f4]      0      {R}{D}│{R}[#6c7086]     --     {R}{D}│{R}",
    f"{D}│{R}[#89b4fa] C++          {R}{D}│{R}[#f9e2af]    0    {R}{D}│{R}[#f9e2af]    0    {R}{D}│{R}[#cdd6f4]       0       {R}{D}│{R}[#cdd6f4]      0      {R}{D}│{R}[#6c7086]     --     {R}{D}│{R}",
    f"{D}│{R}[#f38ba8] Rust         {R}{D}│{R}[#f9e2af]    0    {R}{D}│{R}[#f9e2af]    0    {R}{D}│{R}[#cdd6f4]       0       {R}{D}│{R}[#cdd6f4]      0      {R}{D}│{R}[#6c7086]     --     {R}{D}│{R}",
]

border_bot = f"{D}╰──────────────┴─────────┴─────────┴───────────────┴─────────────┴────────────╯{R}"

def strip_markup(text):
    return re.sub(r'\[/?.*?\]', '', text)

def analyze_row(name, row_str):
    parts = row_str.split('│')
    cleaned_parts = [strip_markup(p) for p in parts[1:-1]]
    lengths = [len(p) for p in cleaned_parts]
    print(f"Row {name}: {cleaned_parts} -> lengths: {lengths}")
    for i, (l, exp) in enumerate(zip(lengths, expected)):
        if l != exp:
            print(f"  --> Cell {i+1} MISMATCH! Has {l}, expected {exp}")

print("Analyzing header...")
analyze_row("Header", header)

print("\nAnalyzing rows...")
for idx, r in enumerate(rows):
    analyze_row(f"Row {idx+1}", r)

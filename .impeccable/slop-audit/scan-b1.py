import re, os, collections
root=r"D:\Coding\Main\sembery"
pages=["index.html","cara-kerja.html","layanan.html","tentang.html","faq.html","pesan.html","waiting-list.html","klaim.html","bayar.html","pesanan.html","status.html","syarat.html","privasi.html","kebijakan.html","komunitas.html","kontak.html","404.html"]
def read(p):
    return open(os.path.join(root,p),encoding='utf-8',errors='replace').read(), open(os.path.join(root,p),encoding='utf-8',errors='replace').read().splitlines()

print("===1 FONT-FAMILY/@font-face/link===")
for p in pages:
    txt,ls=read(p)
    for i,l in enumerate(ls,1):
        if re.search(r'font-family|@font-face|fonts\.googleapis|\.woff2?|fonts\.gstatic',l,re.I):
            print(f"{p}:{i}: {l.strip()[:320]}")

print("\n===4 FONT-SIZE===")
for p in pages:
    txt,ls=read(p); c=collections.Counter(); occ=[]
    for i,l in enumerate(ls,1):
        for m in re.finditer(r'font-size\s*:\s*([^;]+)',l):
            v=m.group(1).strip()
            c[v]+=1; occ.append(f"{i}:{v}")
    print(f"--{p} distinct={dict(c)}")
    print("   occ:", ", ".join(occ))

print("\n===3 BORDER-RADIUS===")
for p in pages:
    txt,ls=read(p); c=collections.Counter(); occ=[]
    for i,l in enumerate(ls,1):
        for m in re.finditer(r'border-radius\s*:\s*([^;]+)',l):
            v=m.group(1).strip(); c[v]+=1; occ.append(f"{i}:{v}")
    print(f"--{p} {dict(c)}")
    print("   occ:", ", ".join(occ))

print("\n===2 COLORS hex/rgb/hsl distinct per page (with first line)===")
allowed={"#ffffff","#f4f4f2","#eceae6","#171512","#403b34","#6e675d","#e2e2e2","#a6a6a6","#8e2f52","#671e3b","#5e1a34","#f7e3ec","#b45f7c","#2456a6","#ffd84d"}
bodylit={"#4a443c","#8a8378","#a84a68","#c9b0bc","#463a52","#221826","#fffdf7"}
for p in pages:
    txt,ls=read(p); first={}
    for i,l in enumerate(ls,1):
        for m in re.finditer(r'#[0-9a-fA-F]{3,8}\\b',l):
            v=m.group(0).lower()
            if len(v)==4: v='#'+''.join(ch*2 for ch in v[1:])
            first.setdefault(v,i)
        for m in re.finditer(r'rgba?\\([^)]+\\)|hsla?\\([^)]+\\)',l):
            v=re.sub(r'\\s+','',m.group(0).lower()); first.setdefault(v,i)
    bad={k:v for k,v in sorted(first.items()) if k not in allowed and k not in bodylit}
    lit={k:v for k,v in sorted(first.items()) if k in bodylit}
    print(f"--{p}: NONFRONTMATTER lines {bad}")
    if lit: print(f"   body-literals {lit}")
    #print(f"   all {sorted(first)}")
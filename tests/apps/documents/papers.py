"""Hand-made test documents: papers.py FOLDER. A book with an outline and links, a form, slides, a sheet with
formats and merged cells, a long table, and texts."""
import os
import sys
import zipfile

D = sys.argv[1]


def pdf(name, pages, index=(), extra=(), shape=None, title="", size=(595, 842)):
    """pages: [(content, [annotations])]; index: [(text, level, page)]; extra: standalone objects that already know their number."""
    obj = {1: None, 2: None, 3: "<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>",
           4: "<</Type/Font/Subtype/Type1/BaseFont/Helvetica-Bold/Encoding/WinAnsiEncoding>>", 5: f"<</Title({title})/Author(Nakar)/CreationDate(D:20260301100000Z)>>"}
    n = 6 + len(extra)
    for i, e in enumerate(extra):
        obj[6 + i] = e
    kids = []
    for cont, notes in pages:
        b = cont.encode("cp1252")
        obj[n] = (f"<</Length {len(b)}>>stream\n").encode() + b + b"\nendstream"
        obj[n + 1] = f"<</Type/Page/Parent 2 0 R/MediaBox[0 0 {size[0]} {size[1]}]/Contents {n} 0 R/Resources<</Font<</F 3 0 R/B 4 0 R>>>>/Annots[{' '.join(notes)}]>>"
        kids.append(n + 1)
        n += 2
    out = ""
    if index:
        base = n
        parents = [i for i, x in enumerate(index) if x[1] == 0]
        for i, (t, niv, p) in enumerate(index):
            herm = parents if niv == 0 else [j for j, x in enumerate(index) if x[1] == 1 and max(k for k in parents if k < j) == max(k for k in parents if k < i)]
            pos = herm.index(i)
            children = [] if niv else [j for j, x in enumerate(index) if x[1] == 1 and j > i and max(k for k in parents if k < j) == i]
            parent = base + len(index) if niv == 0 else base + max(k for k in parents if k < i)
            s = f"<</Title({t})/Parent {parent} 0 R/Dest[{kids[p]} 0 R/XYZ 0 780 0]"
            s += f"/Prev {base + herm[pos - 1]} 0 R" if pos else ""
            s += f"/Next {base + herm[pos + 1]} 0 R" if pos + 1 < len(herm) else ""
            s += f"/First {base + children[0]} 0 R/Last {base + children[-1]} 0 R/Count {len(children)}" if children else ""
            obj[n] = s + ">>"
            n += 1
        obj[n] = f"<</Type/Outlines/First {base + parents[0]} 0 R/Last {base + parents[-1]} 0 R/Count {len(parents)}>>"
        out = f"/Outlines {n} 0 R"
        n += 1
    obj[1] = f"<</Type/Catalog/Pages 2 0 R{out}{f'/AcroForm {shape}' if shape else ''}>>"
    obj[2] = f"<</Type/Pages/Count {len(kids)}/Kids[{' '.join(f'{k} 0 R' for k in kids)}]>>"
    b, pos = b"%PDF-1.6\n%\xe2\xe3\xcf\xd3\n", {}
    for k in sorted(obj):
        pos[k] = len(b)
        o = obj[k]
        b += f"{k} 0 obj".encode() + (o if isinstance(o, bytes) else o.replace("@KID0@", str(kids[0])).encode("cp1252")) + b"endobj\n"
    x = len(b)
    b += f"xref\n0 {n}\n0000000000 65535 f \n".encode() + b"".join(f"{pos.get(i, 0):010d} 00000 {'n' if i in pos else 'f'} \n".encode() for i in range(1, n))
    b += f"trailer<</Size {n}/Root 1 0 R/Info 5 0 R>>\nstartxref\n{x}\n%%EOF\n".encode()
    with open(os.path.join(D, name), "wb") as f:
        f.write(b)


TEXT = ["El mar entra en la bahía dos veces al día y cada vez deja una línea distinta en la arena.",
         "Quien la mira con calma aprende a leerla: aquí llegó el viento, aquí se cansó una ola.",
         "La niña guardó en el bolsillo una concha de nácar y no se lo dijo a nadie.",
         "Por la tarde, el farero apuntó en su cuaderno: marea alta a las 18:40, cielo limpio, sin barcos.",
         "Mañana volverá el agua y borrará la cuenta, como hace siempre con las cosas escritas."]


def book():
    caps = ["La primera marea", "El cuaderno del farero", "Conchas y corrientes", "Una noche sin luna", "El camino de vuelta"]
    pags, ind = [], []
    for p in range(40):
        c, y = "", 770
        if p == 0:
            c = "0.16 0.42 0.47 rg 0 0 595 842 re f 0.95 0.86 0.72 rg 60 120 475 300 re f 1 1 1 rg BT /B 40 Tf 60 640 Td (La marea) Tj 0 -46 Td (y otros relatos) Tj /F 16 Tf 0 -60 Td (Cuentos de la bahía) Tj ET"
            pags.append((c, []))
            continue
        if p % 8 == 1:
            k = p // 8
            c += f"0.1 0.1 0.12 rg BT /B 26 Tf 72 {y} Td ({k + 1}. {caps[k]}) Tj ET "
            ind.append((f"{k + 1}. {caps[k]}", 0, p))
            ind.append(("Al amanecer", 1, p + 2))
            ind.append(("Lo que quedó", 1, p + 5))
            y -= 50
        c += f"0.15 0.15 0.18 rg BT /F 11.5 Tf 17 TL 72 {y} Td "
        ren = 0
        for i in range(8):
            c += f"({TEXT[(p + i) % 5]}) Tj T* "
            ren += 1
            if i % 3 == 2:
                c += "T* "
                ren += 1
        c += "ET "
        notes = []
        if p == 1:
            c += "0 0.3 0.8 rg BT /F 11.5 Tf 72 420 Td (Más en nakar.example) Tj 0 -24 Td (Ir a la página 10) Tj ET "
            notes = ["<</Type/Annot/Subtype/Link/Rect[70 416 200 434]/Border[0 0 0]/A<</S/URI/URI(https://nakar.example/sea)>>>>", "<</Type/Annot/Subtype/Link/Rect[70 392 200 410]/Border[0 0 0]/Dest[@P9@ 0 R/XYZ 0 700 0]>>"]
        c += f"0.5 0.5 0.5 rg BT /F 9 Tf 290 40 Td ({p + 1}) Tj ET"
        pags.append((c, notes))
    # pages starting from object 6, two by two: the tenth is 6 + 2·9 + 1
    pags = [(c, [a.replace("@P9@", str(6 + 2 * 9 + 1)) for a in n]) for c, n in pags]
    pdf("La marea.pdf", pags, ind, title="La marea y otros relatos")


def form():
    y = lambda i: 700 - 46 * i - (40 if i == 4 else 0)
    et = ["Nombre", "Correo", "Ciudad", "Comentarios", "Acepto las condiciones"]
    c = "0.1 0.1 0.12 rg BT /B 24 Tf 72 760 Td (Inscripción al taller) Tj ET " + "".join(f"BT /F 11 Tf 72 {y(i) + 4} Td ({t}) Tj ET " for i, t in enumerate(et))
    da = "/DA(/F 11 Tf 0 g)/F 4/P @KID0@ 0 R/Type/Annot/Subtype/Widget"
    ex = [f"<</FT/Tx/T(nombre)/TU(Tu nombre)/Rect[200 {y(0) - 4} 480 {y(0) + 18}]{da}>>", f"<</FT/Tx/T(correo)/MaxLen 40/Rect[200 {y(1) - 4} 480 {y(1) + 18}]{da}>>",
          f"<</FT/Ch/Ff 131072/T(ciudad)/Opt[(Bogotá)(Cali)(Medellín)]/V(Cali)/Rect[200 {y(2) - 4} 340 {y(2) + 18}]{da}>>",
          f"<</FT/Tx/Ff 4096/T(notas)/Rect[200 {y(3) - 60} 480 {y(3) + 18}]{da}>>",
          f"<</FT/Btn/T(acepto)/V/Off/AS/Off/MK<</CA(4)/BC[0.4]>>/AP<</N<</Si 11 0 R/Off 12 0 R>>>>/Rect[230 {y(4) - 4} 248 {y(4) + 14}]{da}>>",
          "<</Type/XObject/Subtype/Form/BBox[0 0 18 18]/Resources<<>>/Length 44>>stream\n0 0 0 RG 2 w 3 9 m 8 4 l 15 15 l S 0 0 18 18 re\nendstream", "<</Type/XObject/Subtype/Form/BBox[0 0 18 18]/Resources<<>>/Length 21>>stream\n0.4 G 0 0 18 18 re S \nendstream"]
    pdf("Formulario.pdf", [(c, [f"{6 + i} 0 R" for i in range(5)])], extra=ex, shape="<</Fields[6 0 R 7 0 R 8 0 R 9 0 R 10 0 R]/DR<</Font<</F 3 0 R>>>>/DA(/F 11 Tf 0 g)>>", title="Inscripción")


def signed():
    # the signature is invalid, but the paper says it is signed, which is what is checked
    ex = ["<</FT/Sig/T(firma)/V 7 0 R/Rect[0 0 0 0]/F 132/P @KID0@ 0 R/Type/Annot/Subtype/Widget>>",
          "<</Type/Sig/Filter/Adobe.PPKLite/SubFilter/adbe.pkcs7.detached/ByteRange[0 10 20 10]/Contents<00>/M(D:20260301100000Z)>>"]
    pdf("Contrato.pdf", [("BT /B 24 Tf 72 760 Td (Contrato firmado) Tj ET", ["6 0 R"])], extra=ex, shape="<</Fields[6 0 R]/SigFlags 3>>", title="Contrato")


def slides():
    col = ["0.93 0.45 0.35", "0.2 0.55 0.6", "0.55 0.45 0.8", "0.85 0.65 0.3", "0.25 0.45 0.75", "0.3 0.3 0.35"]
    tit = ["Plan de viaje", "Dónde dormimos", "Qué llevamos", "Cuánto cuesta", "Quién conduce", "Gracias"]
    pdf("Plan de viaje.pdf", [(f"{col[i]} rg 0 0 960 540 re f 1 1 1 rg BT /B 64 Tf 80 300 Td ({t}) Tj /F 26 Tf 0 -60 Td (Punto {i + 1} de 6) Tj ET", []) for i, t in enumerate(tit)], title="Plan de viaje", size=(960, 540))


def sheet():
    def c(ref, v, s=0, f=None):
        x = f"<f>{f}</f>" if f else ""
        return f'<c r="{ref}" s="{s}" t="inlineStr"><is><t>{v}</t></is></c>' if isinstance(v, str) else f'<c r="{ref}" s="{s}">{x}<v>{v}</v></c>'
    rows = ['<row r="1">' + c("A1", "Gastos de la casa", 1) + "</row>", '<row r="2">' + "".join(c(f"{l}2", t, 2) for l, t in zip("ABCDE", ["Concepto", "Fecha", "Cantidad", "Precio", "Total"])) + "</row>"]
    things = ["Mercado", "Luz", "Agua", "Internet", "Arreglo de la ventana del salón que da al patio", "Libros", "Transporte", "Plantas"]
    for i in range(60):
        r = i + 3
        rows.append(f'<row r="{r}">' + c(f"A{r}", things[i % 8]) + c(f"B{r}", 46023 + i * 3, 3) + c(f"C{r}", i % 5 + 1) + c(f"D{r}", 12.5 + i * 7.25, 4) + c(f"E{r}", (i % 5 + 1) * (12.5 + i * 7.25), 5 if i % 7 == 3 else 4, f"C{r}*D{r}") + "</row>")
    h1 = ('<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetViews><sheetView workbookViewId="0"><pane ySplit="2" xSplit="1" topLeftCell="B3" state="frozen"/></sheetView></sheetViews>'
          '<cols><col min="1" max="1" width="30" customWidth="1"/><col min="2" max="5" width="14" customWidth="1"/></cols><sheetData>' + "".join(rows) + '</sheetData><mergeCells count="1"><mergeCell ref="A1:E1"/></mergeCells></worksheet>')
    h2 = '<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1">' + c("A1", "Notas") + '</row><row r="2">' + c("A2", "Revisar en enero") + "</row></sheetData></worksheet>"
    est = ('<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><numFmts count="1"><numFmt numFmtId="164" formatCode="#,##0.00\\ &quot;€&quot;"/></numFmts>'
           '<fonts count="3"><font><sz val="11"/></font><font><b/><sz val="14"/><color rgb="FFFFFFFF"/></font><font><b/><sz val="11"/></font></fonts>'
           '<fills count="5"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor rgb="FF2A6F77"/></patternFill></fill>'
           '<fill><patternFill patternType="solid"><fgColor rgb="FFF3E2C7"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor rgb="FFFFD9D0"/></patternFill></fill></fills>'
           '<borders count="1"><border/></borders><cellXfs count="6"><xf/><xf fontId="1" fillId="2" applyFont="1" applyFill="1" applyAlignment="1"><alignment horizontal="center"/></xf><xf fontId="2" fillId="3" applyFont="1" applyFill="1"/>'
           '<xf numFmtId="14" applyNumberFormat="1"/><xf numFmtId="164" applyNumberFormat="1"/><xf numFmtId="164" fillId="4" applyFill="1" applyNumberFormat="1"/></cellXfs></styleSheet>')
    ns, rel = "http://schemas.openxmlformats.org", "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
    with zipfile.ZipFile(os.path.join(D, "Gastos.xlsx"), "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", f'<Types xmlns="{ns}/package/2006/content-types"><Default Extension="xml" ContentType="application/xml"/><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/></Types>')
        z.writestr("_rels/.rels", f'<Relationships xmlns="{ns}/package/2006/relationships"><Relationship Id="r1" Type="{rel}/officeDocument" Target="xl/workbook.xml"/></Relationships>')
        z.writestr("xl/workbook.xml", f'<workbook xmlns="{ns}/spreadsheetml/2006/main" xmlns:r="{rel}"><sheets><sheet name="Gastos" sheetId="1" r:id="r1"/><sheet name="Notas" sheetId="2" r:id="r2"/></sheets></workbook>')
        z.writestr("xl/_rels/workbook.xml.rels", f'<Relationships xmlns="{ns}/package/2006/relationships"><Relationship Id="r1" Type="{rel}/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="r2" Type="{rel}/worksheet" Target="worksheets/sheet2.xml"/><Relationship Id="r3" Type="{rel}/styles" Target="styles.xml"/></Relationships>')
        z.writestr("xl/styles.xml", est)
        z.writestr("xl/worksheets/sheet1.xml", h1)
        z.writestr("xl/worksheets/sheet2.xml", h2)


book()
form()
signed()
slides()
sheet()
with open(os.path.join(D, "Lecturas.csv"), "w", encoding="utf-8") as f:
    f.write("Día;Hora;Altura;Lugar\n" + "".join(f"{i % 28 + 1}/03/2026;{i % 24}:00;{(i * 37 % 420) / 100:.2f};{['Bahía', 'Puerto', 'Playa'][i % 3]}\n".replace(".", ",") for i in range(20000)))
with open(os.path.join(D, "Compras.txt"), "w", encoding="utf-8") as f:
    f.write("Para el sábado\n\n- Pan\n- Tomates\n- Café molido\n\nCall a la tía antes de las seis.\nEl pan, de la panadería de la esquina.\n")
with open(os.path.join(D, "Ideas.md"), "w", encoding="utf-8") as f:
    f.write("# Ideas para la casa\n\nThings **pendientes** y *sueltas*.\n\n- Pintar el salón\n- Plantas en el balcón\n\n1. Medir\n2. Comprar\n\n> El mar siempre vuelve.\n\n[Más ideas](https://nakar.example)\n\n![rastreo](https://nakar.example/foto.png)\n")
with open(os.path.join(D, "Roto.pdf"), "wb") as f:
    f.write(b"%PDF-1.4\nesto no es un pdf\n%%EOF")

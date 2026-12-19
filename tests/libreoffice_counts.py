import json, os, subprocess, sys, time
import uno
from com.sun.star.beans import PropertyValue
from com.sun.star.text.ControlCharacter import PARAGRAPH_BREAK

soffice = r"C:\Program Files\LibreOffice\program\soffice.exe"
proc = subprocess.Popen([soffice, "--headless", "--norestore", "--invisible",
                         "--accept=socket,host=localhost,port=2002;urp;"],
                        stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    local = uno.getComponentContext()
    resolver = local.ServiceManager.createInstanceWithContext("com.sun.star.bridge.UnoUrlResolver", local)
    for _ in range(60):
        try:
            ctx = resolver.resolve("uno:socket,host=localhost,port=2002;urp;StarOffice.ComponentContext")
            break
        except Exception:
            time.sleep(1)
    else:
        raise SystemExit("could not connect")
    desktop = ctx.ServiceManager.createInstanceWithContext("com.sun.star.frame.Desktop", ctx)
    hidden = PropertyValue(); hidden.Name = "Hidden"; hidden.Value = True
    corpus = json.load(open(sys.argv[1], encoding="utf-8"))
    out = []
    for case in corpus:
        doc = desktop.loadComponentFromURL("private:factory/swriter", "_blank", 0, (hidden,))
        # setString keeps "\n" as a character, so break paragraphs by hand.
        for index, line in enumerate(case["text"].split("\n")):
            if index:
                doc.Text.insertControlCharacter(doc.Text.getEnd(), PARAGRAPH_BREAK, False)
            doc.Text.getEnd().setString(line)
        out.append({"name": case["name"], "words": doc.WordCount, "chars": doc.CharacterCount,
                    "paragraphs": doc.ParagraphCount})
        doc.close(True)
    json.dump(out, open(sys.argv[2], "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    try: desktop.terminate()
    except Exception: pass
finally:
    time.sleep(1)
    proc.kill()

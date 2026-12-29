"""Regenerate the two checked-in catalog references with Python 3.9+.

Run python scripts/catalog-docs.py [--check] from any working directory.
Text outside the named markers in each Markdown file is maintained by hand.
"""

import argparse
from collections import Counter
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
# Static minimum allowlist from the product specification, section 8.
REQUIRED = set("""
about powersleep energyrecommendations batterysaver batterysaver-usagedetails storagesense
storagepolicies storagerecommendations disksandvolumes savelocations notifications multitasking
clipboard project remotedesktop activation troubleshoot recovery display display-advanced
display-advancedgraphics nightlight sound sound-devices apps-volume sound-defaultinputproperties
sound-defaultoutputproperties mousetouchpad devices-touchpad bluetooth connecteddevices printers
camera pen usb autoplay devices-touch network-status network-wifi network-wifisettings
network-ethernet network-vpn network-proxy network-airplanemode network-mobilehotspot
network-advancedsettings network-cellular personalization personalization-background
personalization-colors lockscreen personalization-start taskbar themes fonts appsfeatures
defaultapps startupapps optionalfeatures appsforwebsites videoplayback yourinfo signinoptions
emailandaccounts otherusers workplace sync dateandtime regionlanguage regionformatting typing
keyboard-advanced speech gaming-gamebar gaming-gamedvr gaming-gamemode easeofaccess-display
easeofaccess-visualeffects easeofaccess-mousepointer easeofaccess-magnifier
easeofaccess-colorfilter easeofaccess-highcontrast easeofaccess-narrator easeofaccess-audio
easeofaccess-closedcaptioning easeofaccess-keyboard easeofaccess-mouse privacy windowsdefender
deviceencryption findmydevice privacy-location privacy-webcam privacy-microphone
privacy-notifications privacy-accountinfo privacy-contacts privacy-calendar privacy-documents
privacy-downloadsfolder privacy-pictures privacy-videos privacy-feedback search-permissions
windowsupdate windowsupdate-history windowsupdate-activehours windowsupdate-options
windowsupdate-optionalupdates delivery-optimization
""".split())
METHODS = {
    "direct": "کنترل مستقیم",
    "info": "گروه اطلاعات خواندنی",
    "manual": "راهنمای دستی",
    "nav": "مقصد داخلی",
    "link": "پیوند به تنظیمات ویندوز",
}


def table(path, width):
    records = {}
    for number, line in enumerate((ROOT / path).read_text(encoding="utf-8-sig").splitlines(), 1):
        if line.startswith("#"):
            continue
        row = line.split("\t")
        key = row[0]
        if len(row) != width or not key or key in records:
            raise ValueError(f"{path} line {number}: invalid row or duplicate key {key!r}")
        records[key] = row
    return records


def digits(value):
    return str(value).translate(str.maketrans("0123456789.", "۰۱۲۳۴۵۶۷۸۹٫"))


def line(*cells):
    return "| " + " | ".join(str(c).replace("|", r"\|") for c in cells) + " |"


def replace(doc, name, content):
    start, end = [f"<!-- catalog:{name}:{edge} -->" for edge in ("begin", "end")]
    if doc.count(start) != 1 or doc.count(end) != 1 or doc.index(start) >= doc.index(end):
        raise ValueError(f"Missing or ambiguous {name} markers")
    return doc.split(start)[0] + start + "\n\n" + content + "\n\n" + end + doc.split(end)[1]


def generate():
    data = table("crates/catalog/catalog.tsv", 7)
    en = table("assets/locales/en-US/catalog.tsv", 4)
    fa = table("assets/locales/fa-IR/catalog.tsv", 4)
    conditions = table("crates/catalog/requirements.tsv", 3)
    if data.keys() != en.keys() or data.keys() != fa.keys():
        raise ValueError("Both locales must contain exactly the catalog IDs.")
    version = re.search(
        r'^version\s*=\s*"([0-9]+\.[0-9]+\.[0-9]+)"',
        (ROOT / "crates/desktop/Cargo.toml").read_text(encoding="utf-8"),
        re.MULTILINE,
    ).group(1)
    counts = Counter(row[1] for row in data.values())
    suffixes = set()
    matrix = [
        "| Title | Route | ID | Method | Windows suffix | Condition |",
        "|---|---|---|---|---|---|",
    ]
    persian = {kind: [] for kind in METHODS}
    for key, method, group, route, suffix, hardware, build in data.values():
        if method not in METHODS or not route or data[group][1] != "nav":
            raise ValueError(f"Invalid route, method or group for {key}")
        if not all(s.strip() for s in en[key] + fa[key]):
            raise ValueError(f"Missing translation for {key}")
        if bool(suffix) != (method == "link") or suffix in suffixes:
            raise ValueError(f"Invalid or duplicate Windows suffix for {key}")
        target = "—"
        if suffix:
            suffixes.add(suffix)
            target = f"`{suffix}`" + ("" if suffix in REQUIRED else " · Extra")
        labels = []
        if hardware:
            labels.append(conditions[hardware][1])
        if build:
            labels.append(f"Requires Windows build {int(build)}")
        matrix.append(line(en[key][1], f"`{route}`", f"`{key}`", method, target, " · ".join(labels) or "—"))
        persian[method].append((group, line(fa[group][1], fa[key][1], en[key][1], f"`{key}`")))
    missing = REQUIRED - suffixes
    if missing:
        raise ValueError(f"Missing required Windows routes: {sorted(missing)}")

    editable = counts["direct"]
    destinations = counts["nav"]
    total = len(data)
    summary = f"""**RustDeck Systems {version}** · Windows 11 x64

| Catalog measure | Count | Meaning |
|---|---:|---|
| Entries with English and Persian labels | {total}/{total} | Includes {destinations} internal destinations |
| Direct controls | {editable}/{total - destinations} | Share of entries excluding internal navigation |
| Information groups | {counts["info"]} | Read-only system information |
| Manual paths | {counts["manual"]} | Instructions for Windows dialogs |
| Links to Windows Settings | {counts["link"]} | Includes {len(suffixes - REQUIRED)} additional routes |
| Required Windows URI suffixes | {len(REQUIRED & suffixes)}/{len(REQUIRED)} | Product specification §8 |"""

    fa_intro = f"""# فهرست قابلیت‌های RustDeck Systems نسخهٔ {digits(version)}

برای جست‌وجو در برنامه Ctrl+K را بزنید و نام فارسی یا انگلیسی را بنویسید. در صفحهٔ خانه، «همهٔ کنترل‌ها» فهرست {digits(editable)} تنظیم مستقیم را بر اساس گروه نشان می‌دهد. دسترسی هر گزینه به دستگاه، نسخهٔ ویندوز و سیاست‌های حساب بستگی دارد. تغییرها ابتدا به پیش‌نویس می‌روند. پیش از «اعمال» مقادیر را مرور کنید. اگر دستگاه یا مقدار عوض شده باشد ممکن است بازگردانی امکان‌پذیر نباشد."""
    sections = [
        f"هر کدام از {digits(total)} ردیف زیر یک مدخل جست‌وجو است. بخش «پیوندها» صفحهٔ مربوط را در تنظیمات ویندوز باز می‌کند. مسیرهای دستی محل انجام کار را نشان می‌دهند. [گزارش آزمون‌ها](qa.md) و [جدول شرایط و مسیرها](coverage.md) جزئیات بیشتری دارند."
    ]
    for kind, title in METHODS.items():
        rows = [item for _, item in sorted(persian[kind], key=lambda row: row[0])]
        sections.append(f"## {digits(counts[kind])} {title}\n\n"
                        "| گروه | نام فارسی | نام انگلیسی | شناسه |\n"
                        "|---|---|---|---|\n" + "\n".join(rows))
    return {
        "docs/coverage.md": {"summary": summary, "matrix": "\n".join(matrix)},
        "docs/features-fa.md": {"intro": fa_intro, "rows": "\n\n".join(sections)},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if documents are stale")
    args = parser.parse_args()
    changed = False
    for name, sections in generate().items():
        path = ROOT / name
        original = updated = path.read_text(encoding="utf-8")
        for marker, body in sections.items():
            updated = replace(updated, marker, body)
        if updated != original:
            changed = True
            if args.check:
                print(f"Stale {name}", file=sys.stderr)
            else:
                path.write_bytes(updated.encode("utf-8"))
                print(f"Updated {name}")
    return int(changed and args.check)


if __name__ == "__main__":
    sys.exit(main())

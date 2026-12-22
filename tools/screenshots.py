"""Render the public README images offline, without reading the user's desktop."""

from pathlib import Path
from shutil import which

from playwright.sync_api import expect, sync_playwright

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "docs/screenshots"
DEMO = {
    "status": {
        "os_id": "Omarchy", "os_version": "4.6.1", "arch": "x86_64",
        "package_managers": ["pacman"], "components": 7,
    },
    "desktop_shell.list": [
        {
            "id": "caelestia", "name": "Caelestia", "installed": True, "active": False,
            "description": "Caelestia Shell (caelestia-dots)", "issues": [],
            "shell_path": "~/.config/quickshell/caelestia",
            "git": "https://github.com/caelestia-dots/shell",
        },
        {
            "id": "ii", "name": "Omarchy (par défaut)", "installed": True, "active": True,
            "description": "Shell Omarchy natif — barre, launcher et notifications d'origine",
            "shell_path": "/usr/share/omarchy/shell", "issues": [],
        },
    ],
    "profile.list": [
        {"id": "dev", "name": "Développement"},
        {"id": "minimal", "name": "Minimal", "parent": "dev"},
    ],
    "context.list": [],
    "snapshot.list": [
        {"transaction_id": "demo1", "profile_id": "dev", "kind": "profile", "files": 3, "created_at": "1797940800"},
        {"transaction_id": "demo2", "profile_id": "minimal", "kind": "theme", "files": 2, "created_at": "1797935400"},
        {"transaction_id": "demo3", "profile_id": "dev", "kind": "theme", "files": 2, "created_at": "1797852600"},
    ],
}


def respond(route):
    if route.request.url == "http://demo.invalid/":
        return route.fulfill(path=ROOT / "surfaces/gui/index.html", content_type="text/html")
    if route.request.url != "http://demo.invalid/api":
        return route.abort()
    request = route.request.post_data_json
    if request["method"] == "profile.inspect":
        components = ["prompt.starship", "terminal.kitty"]
        if request["params"]["id"] == "dev":
            components.append("shell.zsh")
        data = {"profile": {"version": "0.1.0"}, "components": components}
    else:
        data = DEMO[request["method"]]
    route.fulfill(json={"ok": True, "result": data})


def capture(page, name):
    page.mouse.move(0, 0)
    page.evaluate("document.fonts.ready")
    page.screenshot(path=OUTPUT / f"{name}.png", animations="disabled")


with sync_playwright() as pw:
    OUTPUT.mkdir(parents=True, exist_ok=True)
    browser = pw.chromium.launch(executable_path=which("chromium"))
    page = browser.new_page(viewport={"width": 1280, "height": 960}, locale="fr-FR",
                            timezone_id="Europe/Paris", color_scheme="dark", reduced_motion="reduce")
    page.route("**/*", respond)
    page.goto("http://demo.invalid/")
    switch = page.locator('[data-action="ask-switch-desktop"][data-id="caelestia"]')
    expect(switch).to_be_enabled()
    capture(page, "systems")
    page.set_viewport_size({"width": 1080, "height": 640})
    switch.click()
    expect(page.get_by_role("dialog")).to_be_visible()
    capture(page, "switch")
    page.keyboard.press("Escape")
    page.set_viewport_size({"width": 1160, "height": 540})
    page.emulate_media(color_scheme="light")
    page.locator('[data-section="history"]').click()
    expect(page.locator('[data-action="ask-restore"]')).to_have_count(3)
    capture(page, "history")
    browser.close()

"""uv run --with playwright python tools/test-dialogs.py (Chromium installé).

Le navigateur utilise le vrai HTML et une API simulée, sans accès au bureau.
"""
from pathlib import Path
from shutil import which

from playwright.sync_api import expect, sync_playwright


HTML = Path(__file__).resolve().parents[1] / "surfaces/gui/index.html"
DATA = {
    "status": {"os_id": "Omarchy", "components": 7},
    "desktop_shell.list": [{
        "name": "Caelestia", "id": "caelestia", "installed": True, "issues": [],
        "git": "https://github.com/caelestia-dots/shell",
    }],
    "profile.list": [{"id": "base"}, {"id": "minimal"}],
    "profile.inspect": {}, "context.list": [],
    "profile.plan": {"plan_id": "current", "operations": [{"target_path": "~/.config/starship.toml"}]},
    "profile.apply": {"transaction_id": "tx1"},
    "theme.list": [{"id": "zen"}],
    "theme.plan": {"plan_id": "zen-plan", "operations": [{"target_path": "profiles/minimal/kitty.conf"}]},
    "theme.apply": {"transaction_id": "tx2"},
    "catalog.list": [{"id": "demo"}],
    "snapshot.list": [{"transaction_id": "tx2", "created_at": "1797940800", "files": 1,
                       "kind": "theme", "profile_id": "minimal"}],
    "import.review": {"files": []},
}


def check(page):
    calls = []
    approvals = []
    held = []
    deferred = {"desktop_shell.use", "profile.diff"}
    errors = []
    page.on("pageerror", lambda err: errors.append(str(err)))

    def respond(route):
        if route.request.url == "http://test.local/":
            return route.fulfill(path=HTML, content_type="text/html")
        if route.request.url != "http://test.local/api":
            return route.abort()
        method = route.request.post_data_json["method"]
        calls.append(method)
        if method.endswith(".apply"):
            approvals.append(route.request.post_data_json["params"])
        if method in deferred:
            held.append(route)
            return
        route.fulfill(json={"ok": True, "result": DATA[method]})

    page.route("**/*", respond)
    page.goto("http://test.local/")
    dialog = page.get_by_role("dialog")
    ok = page.locator("#confirm-ok")
    cancel = page.locator("#confirm-cancel")
    switch = page.locator('[data-action="ask-switch-desktop"]')
    switch.click()
    expect(dialog).to_have_accessible_name("Activer le bureau « Caelestia » ?")
    expect(cancel).to_be_focused()
    page.keyboard.press("Tab")
    expect(ok).to_be_focused()
    page.keyboard.press("Escape")
    expect(switch).to_be_focused()
    switch.click()
    page.mouse.click(3, 3)
    expect(dialog).not_to_be_visible()
    assert "desktop_shell.use" not in calls

    switch.click()
    ok.click()
    expect(ok).to_be_disabled()
    page.keyboard.press("Escape")
    expect(dialog).to_be_visible()
    assert calls.count("desktop_shell.use") == 1
    held.pop().fulfill(json={"ok": False, "error": "Bureau précédent restauré"})
    expect(dialog).to_contain_text("Bureau précédent restauré")
    expect(ok).not_to_be_visible()
    cancel.click()

    # The latest preview wins, without changing the target for themes.
    for profile in ["base", "minimal"]:
        with page.expect_request(lambda r: r.method == "POST" and r.post_data_json["method"] == "profile.diff"):
            page.locator(f'[data-action="preview-system"][data-id="{profile}"]').click()
    for profile in ["minimal", "base"]:
        route = held.pop()
        assert route.request.post_data_json["params"]["id"] == profile
        route.fulfill(json={"ok": True, "result": {"id": profile, "plan_id": "old", "files": [{
            "relation": "target_missing", "target_path": f"{profile}.toml",
            "component": "prompt.starship", "strategy": "copy",
        }]}})
        expect(page.locator("#profile-preview")).to_contain_text("minimal.toml")
    expect(page.locator("#profile-preview [data-action=ask-apply-system]")).to_have_attribute("data-id", "minimal")
    page.locator("#profile-preview [data-action=ask-apply-system]").click()
    expect(dialog).to_contain_text("Aperçu périmé")
    expect(ok).not_to_be_visible()
    cancel.click()
    page.locator('[data-action="close-preview"]').click()
    expect(page.locator("#nav-active-name")).to_have_text("base")
    for profile in ["minimal", "base"]:
        page.locator(f'[data-action="select-profile"][data-id="{profile}"]').click()
        expect(page.locator("#nav-active-name")).to_have_text(profile)

    apply = page.locator('[data-action="ask-apply-system"][data-id="minimal"]')
    apply.click()
    expect(dialog).to_contain_text("starship.toml")
    cancel.click()
    expect(page.locator("#nav-active-name")).to_have_text("base")
    assert "profile.apply" not in calls
    deferred.add("profile.plan")
    for plan in [{"operations": []}, {"blocked": True, "operations": [
            {"target_path": "bad.toml", "blocked": True, "detail": "invalide"}]}]:
        apply.click()
        page.keyboard.press("Shift+Tab")
        expect(page.locator("#confirm-close")).to_be_focused()
        held.pop().fulfill(json={"ok": True, "result": plan})
        expect(cancel).to_have_text("Fermer")
        expect(cancel).to_be_focused()
        expect(ok).not_to_be_visible()
        cancel.click()
    deferred.remove("profile.plan")
    apply.click()
    ok.click()
    expect(dialog).not_to_be_visible()
    expect(page.locator("#nav-active-name")).to_have_text("minimal")
    assert calls.count("profile.apply") == 1
    assert approvals == [{"id": "minimal", "approve": True, "plan_id": "current"}]

    page.locator('[data-action="toggle-import"]').click()
    page.locator("#import-desktop [name=url]").fill("https://github.com/team/" + "x" * 260)
    page.locator("#import-desktop [name=id]").fill("demo")
    page.locator("#import-desktop [type=submit]").click()
    expect(dialog).to_contain_text("Installer")
    assert dialog.evaluate("(d) => d.scrollWidth === d.clientWidth && d.matches(':modal')")
    expect(ok).to_be_in_viewport()
    page.locator("#confirm-close").click()
    for section, action, label in [
        ("appearance", "apply-theme", "Appliquer le thème"),
        ("catalog", "catalog-import", "Importer le paquet"),
        ("history", "ask-restore", "Restaurer"),
    ]:
        page.locator(f'[data-section="{section}"]').click()
        page.locator(f'[data-action="{action}"]').click()
        expect(ok).to_have_text(label)
        if section == "appearance":
            expect(dialog).to_contain_text("profiles/minimal/kitty.conf")
            cancel.click()
            assert "theme.apply" not in calls
            page.locator('[data-action="apply-theme"]').click()
            ok.click()
            expect(dialog).not_to_be_visible()
            expect(page.locator("#flash-slot")).to_contain_text("Sauvegarde disponible")
            assert approvals[-1] == {"profile": "minimal", "theme": "zen", "approve": True, "plan_id": "zen-plan"}
            continue
        if section == "history":
            expect(dialog).to_contain_text("déc. 2026")
            expect(dialog).to_contain_text("avant le changement de thème")
        cancel.click()
    page.locator('[data-tab="snapshots"]').focus()
    page.keyboard.press("ArrowRight")
    expect(page.locator('[data-tab="imports"]')).to_be_focused()
    expect(page.locator("#view-root")).to_contain_text("Aucun import en attente")
    assert not {"catalog.import", "snapshot.restore", "desktop_shell.install"}.intersection(calls)
    assert not errors, errors


def check_desktop_recovery(page):
    active = "ii"

    def respond(route):
        nonlocal active
        if route.request.url == "http://test.local/":
            return route.fulfill(path=HTML, content_type="text/html")
        if route.request.url != "http://test.local/api":
            return route.abort()
        method = route.request.post_data_json["method"]
        if method == "desktop_shell.use":
            active = "caelestia"
            result = {"applied": True}
        elif method == "desktop_shell.list":
            result = [
                dict(DATA[method][0], active=active == "caelestia"),
                {"id": "ii", "name": "Omarchy", "active": active == "ii", "installed": True, "issues": []},
            ]
        else:
            result = DATA[method]
        route.fulfill(json={"ok": True, "result": result})

    page.clock.install()
    page.route("**/*", respond)
    page.goto("http://test.local/")
    page.locator('[data-action="ask-switch-desktop"][data-id="caelestia"]').click()
    page.locator("#confirm-ok").click()
    expect(page.get_by_role("dialog")).not_to_be_visible()
    expect(page.locator(".desktop-section .sys-card--active")).to_contain_text("Caelestia")
    active = "ii"
    page.clock.fast_forward(5500)
    expect(page.locator("#flash-slot")).to_contain_text("Bureau détecté : Omarchy")
    expect(page.locator(".desktop-section .sys-card--active")).to_contain_text("Omarchy")


with sync_playwright() as pw:
    browser = pw.chromium.launch(executable_path=which("chromium"))
    for width, height, scheme in [(1280, 800, "dark"), (360, 640, "light"), (640, 320, "dark")]:
        page = browser.new_page(viewport={"width": width, "height": height}, color_scheme=scheme)
        check(page)
        page.close()
        print(f"OK : {width}×{height} ({scheme})")
    check_desktop_recovery(browser.new_page())
    print("OK : retour automatique visible sur les cartes")
    browser.close()

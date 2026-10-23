import QtQuick
import Quickshell
import Quickshell.Io
import qs.Commons
import qs.Ui

// Bar widget: shows the active desktop-shell variant and switches it.
//
// Clic gauche  : variante suivante
// Clic droit   : sélecteur (terminal flottant, fzf)
//
// The switch is spawned with `setsid -f` on purpose: `omarchy-shells use`
// kills the running Quickshell process, which is our own parent. Detached,
// the switcher survives the shell it replaces.
BarWidget {
  id: root

  moduleName: "joan.shell-switcher"

  property string current: "…"
  property var variants: []

  readonly property string glyph: "\uf013"
  readonly property bool showLabel: root.setting("showLabel", true)
  readonly property string bin: (Quickshell.env("HOME") || "") + "/.local/bin/omarchy-shells"
  readonly property string text: root.vertical
    ? root.glyph
    : root.glyph + (root.showLabel ? "  " + root.current : "")

  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  function refresh() {
    if (!listProc.running) listProc.running = true
  }

  function runDetached(args) {
    if (root.bar) root.bar.run("setsid -f \"" + root.bin + "\" " + args)
  }

  function cycle() {
    runDetached("next")
  }

  function pick() {
    if (!root.bar) return
    root.bar.run("omarchy-launch-floating-terminal-with-presentation \""
      + root.bin + " choose\"")
  }

  function switchTo(name) {
    if (!name) return
    runDetached("use " + name)
  }

  function applyList(text) {
    try {
      var rows = JSON.parse(String(text || "[]"))
      if (!Array.isArray(rows)) return
      root.variants = rows
      for (var i = 0; i < rows.length; i++) {
        if (rows[i] && rows[i].active) {
          root.current = String(rows[i].name)
          return
        }
      }
      root.current = "aucune"
    } catch (e) {
      console.log("shell-switcher: réponse invalide: " + e)
    }
  }

  IpcHandler {
    target: "joan.shell-switcher"

    function refresh(): void { root.broadcast("refresh") }
    function next(): void { root.cycle() }
    function use(name: string): void { root.switchTo(name) }
  }

  Process {
    id: listProc
    command: ["bash", "-lc", "\"" + root.bin + "\" list --json"]
    stdout: StdioCollector {
      waitForEnd: true
      onStreamFinished: root.applyList(text)
    }
  }

  Timer {
    interval: 60000
    running: true
    repeat: true
    onTriggered: root.refresh()
  }

  Component.onCompleted: root.refresh()

  WidgetButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: root.text
    fontSize: Style.font.caption
    horizontalMargin: 8
    tooltipText: "Shell : " + root.current
      + "  ·  clic : suivant  ·  clic droit : choisir"
    onPressed: function(mouseButton) {
      if (mouseButton === Qt.RightButton) root.pick()
      else root.cycle()
    }
  }
}

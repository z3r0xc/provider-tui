import QtQuick
import QtQuick.Shapes

// Прямоугольник со ступенчатыми («пиксельными») углами: вырез угла в две ступеньки.
Item {
    id: root
    property color fillColor: theme.surface
    property color strokeColor: theme.border
    property real strokeWidth: 1
    // cut — полный вырез угла, step — размер одной ступеньки (обычно cut / 2).
    property real cut: 8
    property real step: 4

    Shape {
        anchors.fill: parent
        antialiasing: true

        ShapePath {
            id: sp
            strokeColor: root.strokeWidth > 0 ? root.strokeColor : "transparent"
            strokeWidth: root.strokeWidth
            fillColor: root.fillColor
            joinStyle: ShapePath.MiterJoin
            capStyle: ShapePath.SquareCap

            readonly property real hw: root.strokeWidth / 2
            readonly property real x0: hw
            readonly property real y0: hw
            readonly property real x1: Math.max(hw, root.width - hw)
            readonly property real y1: Math.max(hw, root.height - hw)
            readonly property real c: Math.max(0, Math.min(root.cut, (x1 - x0) / 2, (y1 - y0) / 2))
            readonly property real a: Math.min(root.step, c)

            startX: sp.x0 + sp.c
            startY: sp.y0
            PathLine { x: sp.x1 - sp.c; y: sp.y0 }
            PathLine { x: sp.x1 - sp.c; y: sp.y0 + sp.a }
            PathLine { x: sp.x1 - sp.a; y: sp.y0 + sp.a }
            PathLine { x: sp.x1 - sp.a; y: sp.y0 + sp.c }
            PathLine { x: sp.x1; y: sp.y0 + sp.c }
            PathLine { x: sp.x1; y: sp.y1 - sp.c }
            PathLine { x: sp.x1 - sp.a; y: sp.y1 - sp.c }
            PathLine { x: sp.x1 - sp.a; y: sp.y1 - sp.a }
            PathLine { x: sp.x1 - sp.c; y: sp.y1 - sp.a }
            PathLine { x: sp.x1 - sp.c; y: sp.y1 }
            PathLine { x: sp.x0 + sp.c; y: sp.y1 }
            PathLine { x: sp.x0 + sp.c; y: sp.y1 - sp.a }
            PathLine { x: sp.x0 + sp.a; y: sp.y1 - sp.a }
            PathLine { x: sp.x0 + sp.a; y: sp.y1 - sp.c }
            PathLine { x: sp.x0; y: sp.y1 - sp.c }
            PathLine { x: sp.x0; y: sp.y0 + sp.c }
            PathLine { x: sp.x0 + sp.a; y: sp.y0 + sp.c }
            PathLine { x: sp.x0 + sp.a; y: sp.y0 + sp.a }
            PathLine { x: sp.x0 + sp.c; y: sp.y0 + sp.a }
            PathLine { x: sp.x0 + sp.c; y: sp.y0 }
        }
    }
}

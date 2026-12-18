#!/usr/bin/env python3
"""Build docs/design/milly-ui.figcraft with figcraft-cli.

The script creates a FigCraft design file for Milly: theme variables (Light and
Dark modes), tokens, primitives, and the Settings / Built-in plugins / Third-party
plugins screens. It then sets per-frame Dark variable modes and renders previews.

Usage:
    python docs/design/build/milly_ui.py            # build + previews
    python docs/design/build/milly_ui.py --no-preview
"""
from __future__ import annotations

import json
import os
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
DESIGN = ROOT / "docs" / "design"
OUT = DESIGN / "milly-ui.figcraft"
PREVIEWS = DESIGN / "previews"

DEFAULT_CLI = pathlib.Path(r"D:\Program Files\ArtCraft\FigCraft\figcraft-cli.exe")


def find_cli() -> str:
    env = os.environ.get("FIGCRAFT_CLI")
    if env:
        return env
    for name in ("figcraft-cli", "figcraft-cli.exe"):
        found = shutil.which(name)
        if found:
            return found
    if DEFAULT_CLI.is_file():
        return str(DEFAULT_CLI)
    raise SystemExit("figcraft-cli not found; set FIGCRAFT_CLI")


CLI = find_cli()

# ---------------------------------------------------------------------------
# Theme variables: (Light, Dark)
# ---------------------------------------------------------------------------

COLORS = {
    "bg/canvas": ("#ffffff", "#090b11"),
    "bg/surface": ("#fcfcfc", "#14181f"),
    "bg/raised": ("#f7f7f7", "#1b1f28"),
    "bg/overlay": ("#f0f0f0", "#262b36"),
    "bg/subtle": ("#f5f5f5", "#1a1f29"),
    "border/subtle": ("#f0f0f0", "#252a34"),
    "border/default": ("#e6e6e6", "#30353f"),
    "border/strong": ("#d0d4dc", "#3f4550"),
    "text/primary": ("#1a1a1a", "#eaeaea"),
    "text/secondary": ("#333333", "#cccccc"),
    "text/tertiary": ("#666666", "#999999"),
    "text/muted": ("#999999", "#666666"),
    "accent": ("#1471eb", "#4b8ff0"),
    "accent/subtle": ("#dceafc", "#1f3354"),
    "success": ("#0a8f08", "#5fe05b"),
    "success/subtle": ("#e6f9e6", "#16351c"),
    "danger": ("#e03424", "#ff6b5b"),
    "danger/subtle": ("#ffe7e4", "#3d1d1d"),
    "warning": ("#b26a00", "#f0b64a"),
    "warning/subtle": ("#fff3db", "#3c2f16"),
    "switch/off": ("#d0d4dc", "#3f4550"),
    "tile/blue": ("#dbeafe", "#1e2a40"),
    "tile/purple": ("#e9defa", "#2f2740"),
    "tile/green": ("#dcf5dc", "#17351f"),
    "tile/orange": ("#ffe8d6", "#3a2a1c"),
    "tile/teal": ("#d7f2f0", "#163436"),
    "tile/pink": ("#fde2ee", "#3d2030"),
}

TOKEN_VALUES = [
    ("bg/canvas", "фон окна"),
    ("bg/surface", "поверхность"),
    ("bg/raised", "панели"),
    ("bg/overlay", "hover / overlay"),
    ("border/subtle", "мягкая граница"),
    ("border/default", "граница"),
    ("text/primary", "основной текст"),
    ("text/secondary", "вторичный текст"),
    ("text/tertiary", "описания"),
    ("text/muted", "приглушённый"),
    ("accent", "акцент"),
    ("accent/subtle", "акцентная подложка"),
    ("success", "успех"),
    ("success/subtle", "успех · фон"),
    ("danger", "ошибка"),
    ("danger/subtle", "ошибка · фон"),
]

TILE_VARS = ["tile/blue", "tile/purple", "tile/green", "tile/orange", "tile/teal", "tile/pink"]


# ---------------------------------------------------------------------------
# Node helpers
# ---------------------------------------------------------------------------


def paint(value):
    if value is None or value == "none":
        return "none"
    if isinstance(value, str) and value.startswith("#"):
        return value
    return {"$var": value}


def text(
    name,
    chars,
    *,
    size=13,
    weight=400,
    color="text/primary",
    fill=False,
    width=None,
    align=None,
    line_height=None,
    letter_spacing=None,
    opacity=None,
):
    props = {
        "fontFamily": "Inter",
        "fontSize": size,
        "fontWeight": weight,
        "fill": paint(color),
        "textAutoResize": "height" if fill or width is not None else "widthAndHeight",
    }
    if fill:
        props["sizingH"] = "fill"
    if align:
        props["textAlign"] = align
    if line_height is not None:
        props["lineHeight"] = line_height
    if letter_spacing is not None:
        props["letterSpacing"] = letter_spacing
    if opacity is not None:
        props["opacity"] = opacity
    node = {"type": "text", "name": name, "characters": chars, "props": props}
    if width is not None:
        node["width"] = width
    return node


def frame(
    name,
    children=None,
    *,
    w=None,
    h=None,
    x=None,
    y=None,
    layout=None,
    gap=None,
    pad=None,
    fill=None,
    stroke=None,
    stroke_w=1,
    radius=None,
    clip=False,
    main=None,
    cross=None,
    wrap=False,
    sizing_h=None,
    sizing_v=None,
    dashes=None,
    opacity=None,
):
    props = {}
    if layout is not None:
        props["layout"] = layout
    if gap is not None:
        props["gap"] = gap
    if pad is not None:
        props["padding"] = pad
    # FigCraft frames default to an opaque white fill; keep layout containers
    # transparent unless a fill was requested.
    props["fill"] = paint(fill) if fill is not None else "none"
    if stroke is not None:
        props["stroke"] = paint(stroke)
        props["strokeWeight"] = stroke_w
        props["strokeAlign"] = "inside"
    if dashes is not None:
        props["dashes"] = dashes
    if radius is not None:
        props["cornerRadius"] = radius
    if clip:
        props["clip"] = True
    if main:
        props["mainAlign"] = main
    if cross:
        props["crossAlign"] = cross
    if wrap:
        props["wrap"] = True
    if sizing_h:
        props["sizingH"] = sizing_h
    if sizing_v:
        props["sizingV"] = sizing_v
    if opacity is not None:
        props["opacity"] = opacity
    node = {"type": "frame", "name": name, "props": props}
    if children:
        node["children"] = children
    if w is not None:
        node["width"] = w
    if h is not None:
        node["height"] = h
    if x is not None:
        node["x"] = x
    if y is not None:
        node["y"] = y
    return node


def rect(name, color, *, w=None, h=None, radius=None, stroke=None, stroke_w=1):
    props = {"fill": paint(color)}
    if stroke is not None:
        props["stroke"] = paint(stroke)
        props["strokeWeight"] = stroke_w
        props["strokeAlign"] = "inside"
    if radius is not None:
        props["cornerRadius"] = radius
    node = {"type": "rectangle", "name": name, "props": props}
    if w is not None:
        node["width"] = w
    if h is not None:
        node["height"] = h
    return node


def row(name, children, **kw):
    kw.setdefault("layout", "horizontal")
    kw.setdefault("cross", "center")
    return frame(name, children, **kw)


def col(name, children, **kw):
    kw.setdefault("layout", "vertical")
    return frame(name, children, **kw)


def spacer(name="Spacer", *, h=1):
    return frame(name, w=None, h=h, sizing_h="fill", fill="none")


def divider():
    return rect("Divider", "border/subtle", h=1, w=None)


def icon_tile(glyph, *, size=28, fill="tile/blue", tone="accent", font=13, radius=8):
    return frame(
        f"Icon · {glyph}",
        [text("Glyph", glyph, size=font, weight=600, color=tone)],
        w=size,
        h=size,
        layout="horizontal",
        main="center",
        cross="center",
        fill=fill,
        radius=radius,
    )


def switch(on: bool):
    return frame(
        "Switch · on" if on else "Switch · off",
        [rect("Handle", "#ffffff", w=16, h=16, radius=8)],
        w=36,
        h=20,
        layout="horizontal",
        pad=[2, 2, 2, 2],
        main="max" if on else "min",
        cross="center",
        fill="accent" if on else "switch/off",
        radius=10,
    )


def gear_button():
    return frame(
        "Settings gear",
        [text("Gear", "⚙", size=15, color="text/tertiary")],
        w=28,
        h=28,
        layout="horizontal",
        main="center",
        cross="center",
        fill="none",
        radius=6,
    )


def icon_button(glyph, *, label=None):
    return frame(
        f"Icon button · {label or glyph}",
        [text("Glyph", glyph, size=15, color="text/secondary")],
        w=32,
        h=32,
        layout="horizontal",
        main="center",
        cross="center",
        fill="none",
        radius=8,
    )


def button(label, variant="secondary", *, glyph=None, w=None):
    fills = {
        "primary": "accent",
        "secondary": "bg/overlay",
        "ghost": "none",
        "danger": "danger/subtle",
        "soft": "accent/subtle",
    }
    tones = {
        "primary": "#ffffff",
        "secondary": "text/secondary",
        "ghost": "text/secondary",
        "danger": "danger",
        "soft": "accent",
    }
    children = []
    if glyph:
        children.append(text("Glyph", glyph, size=13, color=tones[variant]))
    children.append(text("Label", label, size=13, weight=500, color=tones[variant]))
    node = row(
        f"Button · {label}",
        children,
        h=34,
        pad=[0, 12, 0, 12],
        gap=6,
        fill=fills[variant],
        stroke="border/default" if variant == "secondary" else None,
        radius=8,
        main="center",
    )
    if w is not None:
        node["width"] = w
    return node


def field(value, *, placeholder=False, w=None, fill_width=True, align=None):
    node = row(
        "Field",
        [
            text(
                "Value",
                value,
                size=13,
                color="text/muted" if placeholder else "text/primary",
                fill=fill_width,
                align=align,
            )
        ],
        h=32,
        pad=[0, 10, 0, 10],
        fill="bg/surface",
        stroke="border/default",
        radius=8,
        sizing_h="fill" if w is None else None,
    )
    if w is not None:
        node["width"] = w
    return node


def dropdown(label, *, w=None):
    node = row(
        "Dropdown",
        [
            text("Value", label, size=13, color="text/primary", fill=True),
            text("Chevron", "▾", size=12, color="text/tertiary"),
        ],
        h=32,
        pad=[0, 10, 0, 10],
        fill="bg/surface",
        stroke="border/default",
        radius=8,
        sizing_h="fill" if w is None else None,
    )
    if w is not None:
        node["width"] = w
    return node


def segmented(options, active):
    items = []
    for i, option in enumerate(options):
        selected = i == active
        items.append(
            frame(
                f"Segment · {option}",
                [text("Label", option, size=12, weight=600 if selected else 500, color="text/primary" if selected else "text/tertiary")],
                pad=[5, 10, 5, 10],
                fill="accent/subtle" if selected else "none",
                radius=6,
            )
        )
    return row("Segmented", items, pad=[2, 2, 2, 2], gap=2, fill="bg/subtle", stroke="border/subtle", radius=8)


def tag(label, tone="muted"):
    styles = {
        "success": ("success/subtle", "success"),
        "danger": ("danger/subtle", "danger"),
        "accent": ("accent/subtle", "accent"),
        "muted": ("bg/overlay", "text/tertiary"),
        "outline": ("none", "text/tertiary"),
    }
    fill, color = styles[tone]
    return frame(
        f"Tag · {label}",
        [text("Tag label", label, size=11, weight=500, color=color)],
        h=22,
        pad=[0, 8, 0, 8],
        layout="horizontal",
        main="center",
        cross="center",
        fill=fill,
        stroke="border/default" if tone == "outline" else None,
        radius=11,
    )


def search_field(placeholder):
    return row(
        "Search field",
        [text("Placeholder", placeholder, size=13, color="text/muted", fill=True)],
        h=34,
        pad=[0, 12, 0, 12],
        fill="bg/surface",
        stroke="border/default",
        radius=8,
        sizing_h="fill",
    )


def settings_row(label, desc, control, *, error=None):
    text_col = col(
        "Text",
        [
            text("Label", label, size=14, weight=500, color="text/primary", fill=True),
            text("Description", desc, size=12, color="text/tertiary", fill=True),
        ]
        + ([text("Error", error, size=12, color="danger", fill=True)] if error else []),
        gap=2,
        sizing_h="fill",
    )
    return row(f"Setting · {label}", [text_col, control], pad=[9, 0, 9, 0], gap=16, sizing_h="fill")


def block(title, rows, *, pad=None):
    items = []
    for i, row_node in enumerate(rows):
        if i:
            items.append(divider())
        items.append(row_node)
    card = col(
        "Block card",
        items,
        pad=pad or [4, 16, 4, 16],
        fill="bg/surface",
        stroke="border/subtle",
        radius=12,
        sizing_h="fill",
    )
    return col(
        f"Block · {title}",
        [
            text("Block title", title, size=13, weight=600, color="text/primary", fill=True),
            card,
        ],
        gap=8,
        sizing_h="fill",
    )


def intro_card(title, desc, actions=None):
    children = [
        text("Intro desc", desc, size=13, color="text/secondary", fill=True),
    ]
    if actions:
        children.append(row("Intro actions", actions, gap=8))
    return col(
        f"Intro · {title}",
        children,
        pad=[12, 14, 12, 14],
        gap=10,
        fill="bg/subtle",
        stroke="border/subtle",
        radius=12,
        sizing_h="fill",
    )


def plugin_row(name, desc, glyph, tile, *, gear=False, on=False, error=None, badge=None):
    text_col = col(
        "Text",
        [
            text("Plugin name", name, size=14, weight=600, color="text/primary", fill=True),
            text("Plugin description", desc, size=12, color="text/tertiary", fill=True),
        ]
        + ([text("Plugin error", error, size=12, color="danger", fill=True)] if error else []),
        gap=2,
        sizing_h="fill",
    )
    controls = []
    if gear:
        controls.append(gear_button())
    else:
        controls.append(frame("Gear placeholder", w=28, h=28, fill="none"))
    if badge:
        controls.append(badge)
    controls.append(switch(on))
    return row(
        f"Plugin row · {name}",
        [icon_tile(glyph, fill=tile), text_col] + controls,
        pad=[9, 0, 9, 0],
        gap=12,
        sizing_h="fill",
    )


def plugin_install_row(name, desc, glyph, tile):
    text_col = col(
        "Text",
        [
            text("Plugin name", name, size=14, weight=600, color="text/primary", fill=True),
            text("Plugin description", desc, size=12, color="text/tertiary", fill=True),
        ],
        gap=2,
        sizing_h="fill",
    )
    return row(
        f"Plugin row · {name}",
        [icon_tile(glyph, fill=tile), text_col, tag("Не установлен", "outline"), button("Установить", "secondary", w=104)],
        pad=[9, 0, 9, 0],
        gap=12,
        sizing_h="fill",
    )


# ---------------------------------------------------------------------------
# Settings screens
# ---------------------------------------------------------------------------

SETTINGS_NAV = [
    ("Интерфейс", "◐"),
    ("Редактор", "✎"),
    ("Чтение", "▤"),
    ("Читалка", "▭"),
    ("Файлы и ссылки", "▣"),
    ("Горячие клавиши", "⌨"),
    ("Система", "⚙"),
]

BUILTIN_PLUGINS = [
    ("Быстрый переход", "⚡", "tile/orange", True, True),
    ("Восстановление файлов", "↺", "tile/green", True, True),
    ("Базы данных", "▦", "tile/blue", True, True),
    ("Шаблоны", "▤", "tile/purple", True, True),
    ("Диктовка", "◉", "tile/teal", True, True),
    ("Книги", "▭", "tile/pink", True, True),
]

THIRDPARTY_PLUGINS = [
    ("Kanban", "▥", "tile/blue", True, True),
    ("Style Settings", "◐", "tile/purple", True, True),
]

BUILTIN_ROWS = [
    ("Базы данных", "Создавайте базы данных, запрашивая свойства заметок.", "▦", "tile/blue", True, True, None),
    ("Быстрый переход", "Быстро переходите к любому файлу, не отрывая рук от клавиатуры. Вызывается по сочетанию клавиш Ctrl/Cmd+O.", "⚡", "tile/orange", True, True, None),
    ("Веб-просмотр", "Открывайте внешние ссылки на веб-страницы внутри Milly.", "◎", "tile/teal", False, False, None),
    ("Восстановление файлов", "Позволяет восстановить недавние снимки файлов после случайной потери данных. Снимки делаются только для Markdown-файлов.", "↺", "tile/green", True, True, None),
    ("Граф", "Графическое представление связей между заметками.", "⁂", "tile/purple", False, True, None),
    ("Диктовка", "Записывает голос и превращает его в текст заметки.", "◉", "tile/pink", True, True, None),
    ("Ежедневные заметки", "Открывает сегодняшнюю ежедневную заметку либо создаёт новую.", "▣", "tile/blue", False, True, None),
    ("Закладки", "Добавляйте в закладки часто используемые файлы и поисковые запросы.", "★", "tile/orange", False, True, None),
    ("Исходящие ссылки", "Показывает исходящие ссылки и обнаруживает в заметке упоминания, не связанные с другими заметками.", "↗", "tile/green", False, True, None),
    ("Шаблоны", "Создавайте заметки по шаблонам и управляйте папкой шаблонов.", "▤", "tile/purple", True, True, None),
]

THIRDPARTY_ROWS = [
    ("Kanban", "Канбан-доски поверх заметок и свойств.", "▥", "tile/blue", True, True),
    ("Style Settings", "Настройка тем и оформления без правки файлов.", "◐", "tile/purple", True, True),
    ("Lua Demo", "Пример Lua-пака из базы: команда и приветствие.", "◆", "tile/teal", False, False),
    ("GitPack", "Плагин, установленный из GitHub-релиза.", "◇", "tile/orange", False, True),
]


def sidebar(active):
    """active = 'builtin' | 'thirdparty' | plugin short name."""
    items = [
        row(
            "Sidebar title row",
            [text("Title", "Настройки", size=16, weight=600, color="text/primary", fill=True), icon_button("✕", label="Закрыть")],
            h=32,
            gap=8,
            sizing_h="fill",
        ),
        row(
            "Sidebar search",
            [text("Search placeholder", "Поиск настроек…", size=12, color="text/muted", fill=True)],
            h=30,
            pad=[0, 9, 0, 9],
            fill="bg/surface",
            stroke="border/default",
            radius=7,
            sizing_h="fill",
        ),
        col(
            "Nav · App settings",
            [text("Group caption", "Настройки", size=11, weight=600, color="text/tertiary")]
            + [
                row(
                    f"Nav · {label}",
                    [text("Nav icon", icon, size=13, color="text/tertiary", width=18), text("Nav label", label, size=13, color="text/secondary")],
                    h=30,
                    pad=[0, 8, 0, 8],
                    gap=6,
                    fill="none",
                    radius=6,
                    sizing_h="fill",
                )
                for label, icon in SETTINGS_NAV
            ],
            gap=1,
            sizing_h="fill",
        ),
        col(
            "Nav · Built-in plugins",
            [
                row(
                    "Nav · Встроенные плагины (list)",
                    [
                        text("Nav icon", "◈", size=13, color="accent" if active == "builtin" else "text/tertiary", width=18),
                        text(
                            "Nav label",
                            "Встроенные плагины",
                            size=13,
                            weight=600 if active == "builtin" else 500,
                            color="accent" if active == "builtin" else "text/secondary",
                        ),
                    ],
                    h=30,
                    pad=[0, 8, 0, 8],
                    gap=6,
                    fill="accent/subtle" if active == "builtin" else "none",
                    radius=6,
                    sizing_h="fill",
                )
            ]
            + [
                row(
                    f"Nav · {name}",
                    [
                        text("Nav bullet", "·", size=13, color="text/tertiary", width=18),
                        text(
                            "Nav label",
                            name,
                            size=12.5,
                            weight=600 if active == name else 400,
                            color="accent" if active == name else "text/secondary",
                        ),
                    ],
                    h=27,
                    pad=[0, 8, 0, 8],
                    gap=6,
                    fill="accent/subtle" if active == name else "none",
                    radius=6,
                    sizing_h="fill",
                )
                for name, _glyph, _tile, _gear, _on in BUILTIN_PLUGINS
            ],
            gap=1,
            sizing_h="fill",
        ),
        col(
            "Nav · Third-party plugins",
            [
                row(
                    "Nav · Сторонние плагины (list)",
                    [
                        text("Nav icon", "◇", size=13, color="accent" if active == "thirdparty" else "text/tertiary", width=18),
                        text(
                            "Nav label",
                            "Сторонние плагины",
                            size=13,
                            weight=600 if active == "thirdparty" else 500,
                            color="accent" if active == "thirdparty" else "text/secondary",
                        ),
                    ],
                    h=30,
                    pad=[0, 8, 0, 8],
                    gap=6,
                    fill="accent/subtle" if active == "thirdparty" else "none",
                    radius=6,
                    sizing_h="fill",
                )
            ]
            + [
                row(
                    f"Nav · {name}",
                    [
                        text("Nav bullet", "·", size=13, color="text/tertiary", width=18),
                        text(
                            "Nav label",
                            name,
                            size=12.5,
                            weight=600 if active == name else 400,
                            color="accent" if active == name else "text/secondary",
                        ),
                    ],
                    h=27,
                    pad=[0, 8, 0, 8],
                    gap=6,
                    fill="accent/subtle" if active == name else "none",
                    radius=6,
                    sizing_h="fill",
                )
                for name, _glyph, _tile, _gear, _on in THIRDPARTY_PLUGINS
            ],
            gap=1,
            sizing_h="fill",
        ),
    ]
    return col("Sidebar", items, w=240, sizing_v="fill", gap=8, pad=[14, 12, 12, 12], fill="bg/raised")


def settings_shell(name, active, detail, *, dark=False, x=0, y=0):
    node = frame(
        name,
        [
            sidebar(active),
            rect("Sidebar divider", "border/subtle", w=1, h=800),
            col("Detail pane", detail, sizing_h="fill", sizing_v="fill", pad=[22, 26, 22, 26], gap=14, fill="bg/canvas"),
        ],
        w=1120,
        h=800,
        x=x,
        y=y,
        layout="horizontal",
        cross="min",
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )
    return node


def builtin_list_detail(dark=False):
    rows = []
    for i, (name, desc, glyph, tile, gear, on, error) in enumerate(BUILTIN_ROWS):
        if i:
            rows.append(divider())
        rows.append(plugin_row(name, desc, glyph, tile, gear=gear, on=on, error=error))
    return [
        row(
            "Detail header",
            [
                text("Detail title", "Встроенные плагины", size=20, weight=600, color="text/primary", fill=True),
                icon_button("✕", label="Закрыть"),
            ],
            h=34,
            sizing_h="fill",
        ),
        text(
            "Detail description",
            "Включайте и выключайте встроенные возможности Milly. Шестерёнка есть только у плагинов, для которых есть страница настроек; такие плагины появляются в списке слева.",
            size=13,
            color="text/tertiary",
            fill=True,
            line_height=19,
        ),
        search_field("Поиск встроенных плагинов…"),
        col(
            "Available built-in plugins card",
            rows,
            pad=[2, 16, 2, 16],
            fill="bg/surface",
            stroke="border/subtle",
            radius=12,
            sizing_h="fill",
        ),
    ]


def thirdparty_list_detail(dark=False):
    rows = []
    for i, (name, desc, glyph, tile, gear, on) in enumerate(THIRDPARTY_ROWS):
        if i:
            rows.append(divider())
        rows.append(plugin_row(name, desc, glyph, tile, gear=gear, on=on))
    return [
        row(
            "Detail header",
            [
                text("Detail title", "Сторонние плагины", size=20, weight=600, color="text/primary", fill=True),
                icon_button("✕", label="Закрыть"),
            ],
            h=34,
            sizing_h="fill",
        ),
        text(
            "Detail description",
            "Плагины, установленные из каталога, GitHub или папки базы. Включение и выключение работает так же, как у встроенных.",
            size=13,
            color="text/tertiary",
            fill=True,
            line_height=19,
        ),
        search_field("Поиск сторонних плагинов…"),
        col(
            "Third-party plugins card",
            rows,
            pad=[2, 16, 2, 16],
            fill="bg/surface",
            stroke="border/subtle",
            radius=12,
            sizing_h="fill",
        ),
        text(
            "Note",
            "Новые плагины устанавливаются из каталога и GitHub в разделе «Доступные».",
            size=12,
            color="text/tertiary",
            fill=True,
        ),
    ]


def plugin_detail_detail():
    overview = row(
        "Overview card",
        [
            icon_tile("▦", size=40, fill="tile/blue", font=18),
            col(
                "Overview text",
                [
                    row(
                        "Overview title row",
                        [
                            text("Plugin title", "Базы данных", size=20, weight=600, color="text/primary"),
                            tag("Включён", "success"),
                        ],
                        gap=10,
                    ),
                    text("Plugin description", "Создавайте базы данных, запрашивая свойства заметок.", size=13, color="text/tertiary", fill=True),
                ],
                gap=4,
                sizing_h="fill",
            ),
            switch(True),
        ],
        pad=[14, 16, 14, 16],
        gap=14,
        fill="bg/surface",
        stroke="border/subtle",
        radius=12,
        sizing_h="fill",
    )
    settings = block(
        "Настройки",
        [
            settings_row("Папка баз", "Где Milly ищет файлы .base", field(".milly/bases", w=220)),
            settings_row("Открывать по клику", "Открывать базу в текущей вкладке", switch(True)),
            settings_row("Показывать сводку", "Строка с количеством заметок над таблицей", switch(True)),
            settings_row("Сортировка по умолчанию", "Порядок строк без явной сортировки в файле", dropdown("По имени", w=170)),
            settings_row("Лимит строк", "Максимум строк в таблице за один раз", field("200", w=96, align="center")),
            settings_row("Формат даты", "Как показывать даты в свойствах", field("DD.MM.YYYY", w=150)),
        ],
    )
    details = block(
        "Сведения",
        [
            settings_row("ID", "milly.bases", text("Value", "Встроенный", size=13, color="text/secondary")),
            settings_row("Состояние", "Активен · версия 0.4.0", tag("Активен", "success")),
            settings_row("Разрешения", "Чтение заметок", text("Value", "Чтение", size=13, color="text/tertiary")),
        ],
    )
    return [
        text("Breadcrumbs", "Встроенные плагины  ›  Базы данных", size=12, color="text/tertiary"),
        overview,
        settings,
        details,
        text(
            "Note",
            "Настройки применяются сразу. Ключ и источник настройки не повторяются в каждой строке — они живут в блоке «Сведения».",
            size=12,
            color="text/tertiary",
            fill=True,
        ),
    ]


# ---------------------------------------------------------------------------
# Tokens / UI kit / ideas
# ---------------------------------------------------------------------------


def swatch(name, desc, dark=False):
    light, dark_value = COLORS[name]
    value = f"Light {light}  ·  Dark {dark_value}"
    return col(
        f"Swatch · {name}",
        [
            rect("Color", name, w=126, h=26, radius=5, stroke="border/default"),
            text("Token", name, size=11, weight=600, color="text/primary", fill=True),
            text("Usage", desc, size=10.5, color="text/tertiary", fill=True),
            text("Values", value, size=9.5, color="text/muted", fill=True),
        ],
        w=132,
        pad=8,
        gap=4,
        fill="bg/surface",
        stroke="border/subtle",
        radius=8,
    )


def tokens_frame(name, dark=False, x=0, y=0):
    swatches = [swatch(token, desc, dark) for token, desc in TOKEN_VALUES]
    rows = [row("Swatch row", swatches[i : i + 4], gap=10, cross="min") for i in range(0, len(swatches), 4)]
    typography = [
        ("Heading · 20 / 600", 20, 600, "text/primary"),
        ("Title · 16 / 600", 16, 600, "text/primary"),
        ("Label · 14 / 500", 14, 500, "text/primary"),
        ("Body · 14 / 400", 14, 400, "text/secondary"),
        ("Description · 13 / 400", 13, 400, "text/tertiary"),
        ("Caption · 12 / 400", 12, 400, "text/tertiary"),
        ("Error · 13 / 400", 13, 400, "danger"),
    ]
    typo_rows = [
        row(
            f"Type · {label}",
            [
                text("Type sample", "Тихий Markdown-редактор", size=size, weight=weight, color=color, width=330),
                text("Type spec", label, size=11, color="text/tertiary"),
            ],
            gap=12,
        )
        for label, size, weight, color in typography
    ]
    scale = row(
        "Spacing scale",
        [
            col(
                f"Space · {v}",
                [rect("Block", "accent/subtle", w=max(4, v), h=20, radius=3), text("Label", str(v), size=10, color="text/tertiary")],
                gap=4,
                cross="center",
            )
            for v in (4, 6, 8, 12, 16, 24, 32)
        ],
        gap=12,
        cross="max",
    )
    return col(
        name,
        [
            text("Title", f"Milly · {'тёмная' if dark else 'светлая'} тема", size=20, weight=600, color="text/primary"),
            text(
                "Subtitle",
                "Переменные Milly Theme привязаны к слоям: переключите режим фрейма или поменяйте значение — цвета обновятся везде.",
                size=12,
                color="text/tertiary",
                fill=True,
            ),
            *rows,
            text("Type section", "Типографика", size=13, weight=600, color="text/primary"),
            col("Typography", typo_rows, gap=4),
            text("Scale section", "Отступы и радиусы", size=13, weight=600, color="text/primary"),
            scale,
        ],
        w=640,
        h=900,
        x=x,
        y=y,
        pad=24,
        gap=12,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def primitives_elements_frame(x=0, y=0):
    return col(
        "UI Kit · Элементы",
        [
            text("Title", "Milly UI Kit · элементы", size=20, weight=600, color="text/primary"),
            text(
                "Subtitle",
                "Базовые контролы и блоки. Цвета — переменные Milly Theme, типографика — Inter из дизайн-системы Milly.",
                size=12,
                color="text/tertiary",
                fill=True,
            ),
            text("Section · Buttons", "Кнопки и иконки", size=13, weight=600, color="text/primary"),
            row(
                "Buttons row",
                [
                    button("Создать заметку", "primary"),
                    button("Открыть", "secondary"),
                    button("Подробнее ›", "ghost"),
                    button("Удалить", "danger"),
                    icon_button("⚙", label="Настройки"),
                    icon_button("+", label="Добавить"),
                    icon_button("⋯", label="Ещё"),
                ],
                gap=10,
            ),
            text("Section · Fields", "Поля и переключатели", size=13, weight=600, color="text/primary"),
            row(
                "Fields row",
                [
                    field("Поиск по заметкам…", placeholder=True, w=250),
                    dropdown("Интерфейс", w=160),
                    segmented(["Доступные", "Дополнительно"], 0),
                    switch(True),
                    switch(False),
                    field("200", w=84, align="center"),
                ],
                gap=12,
                wrap=True,
                sizing_h="fill",
            ),
            text("Section · Chips", "Чипы и состояния", size=13, weight=600, color="text/primary"),
            row(
                "Chips row",
                [
                    tag("Включён", "success"),
                    tag("Отключён", "muted"),
                    tag("Ошибка", "danger"),
                    tag("Не установлен", "outline"),
                    tag("Встроенный", "muted"),
                    tag("GitHub", "accent"),
                ],
                gap=8,
            ),
            row(
                "Cards row",
                [
                    intro_card(
                        "Каталог",
                        "Обновите каталог плагинов или перезагрузите уже установленные паки из папки базы.",
                        [button("Обновить каталог", "secondary"), button("Перезагрузить", "secondary")],
                    ),
                    block(
                        "Пример настроек",
                        [
                            settings_row("Показывать прогресс", "Процент прочитанного в полосе заметки", switch(True)),
                            settings_row("Ширина колонки", "Сколько символов помещается в строке", field("80", w=96, align="center")),
                        ],
                    ),
                ],
                gap=16,
                cross="min",
                sizing_h="fill",
            ),
        ],
        w=1120,
        h=620,
        x=x,
        y=y,
        pad=26,
        gap=12,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def primitives_plugins_frame(x=1220, y=0):
    rows = [
        plugin_row("Базы данных", "Создавайте базы данных, запрашивая свойства заметок.", "▦", "tile/blue", gear=True, on=True),
        divider(),
        plugin_row("Веб-просмотр", "Открывайте внешние ссылки на веб-страницы внутри Milly.", "◎", "tile/teal", gear=False, on=False),
        divider(),
        plugin_row(
            "Сломанный плагин",
            "Плагин установлен, но не смог загрузиться.",
            "!",
            "tile/pink",
            gear=True,
            on=True,
            error="Ошибка загрузки: manifest.toml не найден",
        ),
        divider(),
        plugin_row("Граф", "Графическое представление связей между заметками.", "⁂", "tile/purple", gear=False, on=True),
        divider(),
        plugin_install_row("Новый плагин", "Доступен в каталоге, но ещё не установлен.", "◈", "tile/orange"),
    ]
    return col(
        "UI Kit · Строки плагинов",
        [
            text("Title", "Строки плагинов · состояния", size=20, weight=600, color="text/primary"),
            text(
                "Subtitle",
                "Шестерёнка есть только у плагинов с настройками; у плагинов «просто есть/нет» — только переключатель. Строка с ошибкой показывает её под описанием.",
                size=12,
                color="text/tertiary",
                fill=True,
            ),
            col("Plugin states card", rows, pad=[2, 16, 2, 16], fill="bg/surface", stroke="border/subtle", radius=12, sizing_h="fill"),
            row(
                "Controls legend",
                [
                    tag("Шестерёнка → страница настроек", "accent"),
                    tag("Переключатель → включён / отключён", "muted"),
                    tag("Кнопка → установить / обновить", "outline"),
                ],
                gap=8,
            ),
        ],
        w=1120,
        h=620,
        x=x,
        y=y,
        pad=26,
        gap=14,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def primitives_frame(x=0, y=0):
    return col(
        "UI Kit · Строки настроек",
        [
            text("Title", "Блоки и строки настроек", size=20, weight=600, color="text/primary"),
            text(
                "Subtitle",
                "Строка = название + человеческое описание + один контрол справа. Технические детали не дублируются в каждой строке.",
                size=12,
                color="text/tertiary",
                fill=True,
            ),
            block(
                "Блок настроек",
                [
                    settings_row("Основное", "Переключатель справа от подписи", switch(True)),
                    settings_row("Выпадающий список", "Одно значение из списка", dropdown("Сбалансированный", w=190)),
                    settings_row("Текстовое поле", "Короткое значение или путь", field("milly", w=180)),
                    settings_row("Секретный ключ", "Хранится зашифрованным на этом устройстве", field("••••••••", w=180)),
                    settings_row("Ошибка поля", "Подсказка под строкой красным цветом", field("неверное значение", w=180), error="Значение должно быть числом"),
                ],
            ),
        ],
        w=640,
        h=520,
        x=x,
        y=y,
        pad=26,
        gap=14,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def ideas_frame():
    return col(
        "Идеи · свободный холст",
        [
            text("Title", "Свободный холст для идей", size=20, weight=600, color="text/primary"),
            text(
                "Hint",
                "Копируйте сюда компоненты с других страниц, переставляйте блоки и подписывайте фрейм или добавьте текстовую пометку рядом. Название фрейма и текст на холсте — это ваше ТЗ.",
                size=13,
                color="text/tertiary",
                fill=True,
                line_height=20,
            ),
            spacer("Empty", h=1),
        ],
        w=1120,
        h=760,
        pad=26,
        gap=12,
        fill="bg/canvas",
        stroke="border/strong",
        radius=12,
        dashes=[6, 4],
    )


# ---------------------------------------------------------------------------
# Main build
# ---------------------------------------------------------------------------


def build_commands():
    commands = []

    def add(name, params):
        commands.append({"command": name, "params": params})

    add("page.rename", {"name": "00 · Токены"})
    add(
        "variable.createCollection",
        {"name": "Milly Theme", "modes": ["Light", "Dark"]},
    )
    for token, (light, dark) in COLORS.items():
        add(
            "variable.create",
            {
                "collection": "Milly Theme",
                "name": token,
                "type": "color",
                "value": light,
                "values": {"Light": light, "Dark": dark},
            },
        )
    add("page.setBackground", {"color": "#eef0f4"})

    dark_frames: set[str] = set()

    def add_frame(node, *, dark=False):
        if dark:
            dark_frames.add(node["name"])
        add("node.create", node)

    add_frame(tokens_frame("Tokens — Light", x=0, y=0))
    add_frame(tokens_frame("Tokens — Dark", dark=True, x=680, y=0), dark=True)

    add("page.add", {"name": "01 · Настройки"})
    add("page.setBackground", {"color": "#eef0f4"})
    add_frame(
        settings_shell(
            "Настройки — Встроенные плагины (light)",
            "builtin",
            builtin_list_detail(),
            x=0,
            y=0,
        )
    )
    add_frame(
        settings_shell(
            "Настройки — Сторонние плагины (light)",
            "thirdparty",
            thirdparty_list_detail(),
            x=1160,
            y=0,
        )
    )
    add_frame(
        settings_shell(
            "Плагин — Базы данных (light)",
            "Базы данных",
            plugin_detail_detail(),
            x=0,
            y=860,
        )
    )
    add_frame(
        settings_shell(
            "Настройки — Встроенные плагины (dark)",
            "builtin",
            builtin_list_detail(dark=True),
            dark=True,
            x=1160,
            y=860,
        ),
        dark=True,
    )
    add_frame(
        settings_shell(
            "Плагин — Базы данных (dark)",
            "Базы данных",
            plugin_detail_detail(),
            dark=True,
            x=2320,
            y=0,
        ),
        dark=True,
    )

    add("page.add", {"name": "02 · Примитивы"})
    add("page.setBackground", {"color": "#eef0f4"})
    add_frame(primitives_elements_frame(x=0, y=0))
    add_frame(primitives_plugins_frame(x=1160, y=0))
    add_frame(primitives_frame(x=0, y=660))

    add("page.add", {"name": "03 · Идеи"})
    add("page.setBackground", {"color": "#eef0f4"})
    add_frame(ideas_frame())

    return commands, dark_frames


def run_cli(args, *, cwd=None, check=True):
    result = subprocess.run(
        [CLI, *args],
        cwd=cwd,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if check and result.returncode != 0:
        raise SystemExit(f"figcraft-cli {' '.join(args)} failed ({result.returncode}):\n{result.stdout}\n{result.stderr}")
    return result


def build(no_preview=False):
    DESIGN.mkdir(parents=True, exist_ok=True)
    commands, dark_frames = build_commands()
    script = DESIGN / "build" / "milly-ui.json"
    script.write_text(json.dumps(commands, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")

    result = run_cli(["run", str(script), "--out", str(OUT)])
    results = []
    for line in result.stdout.splitlines():
        line = line.strip()
        if line.startswith("{"):
            results.append(json.loads(line))

    # Match each top-level frame by creation order and set Dark mode on dark frames.
    created_frames = [r for r in results if r.get("command") == "node.create" and r.get("ok")]
    mode_commands = []
    for frame_result, frame_name in zip(created_frames, [cmd["params"].get("name") for cmd in commands if cmd["command"] == "node.create"]):
        if frame_name in dark_frames:
            mode_commands.append(
                {
                    "command": "variable.setMode",
                    "params": {
                        "ids": [frame_result["result"]["id"]],
                        "collection": "Milly Theme",
                        "mode": "Dark",
                    },
                }
            )
    if mode_commands:
        modes_script = DESIGN / "build" / "milly-ui-modes.json"
        modes_script.write_text(json.dumps(mode_commands, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
        run_cli(["run", str(modes_script), "--in", str(OUT), "--out", str(OUT), "--in-place"])

    info = run_cli(["info", str(OUT)])
    print(info.stdout.strip())

    if no_preview:
        return
    PREVIEWS.mkdir(parents=True, exist_ok=True)
    preview_frames = [
        ("Tokens — Light", "tokens-light.png"),
        ("Tokens — Dark", "tokens-dark.png"),
        ("Настройки — Встроенные плагины (light)", "settings-builtin-light.png"),
        ("Настройки — Встроенные плагины (dark)", "settings-builtin-dark.png"),
        ("Настройки — Сторонние плагины (light)", "settings-thirdparty-light.png"),
        ("Плагин — Базы данных (light)", "plugin-databases-light.png"),
        ("Плагин — Базы данных (dark)", "plugin-databases-dark.png"),
        ("UI Kit · Элементы", "kit-elements.png"),
        ("UI Kit · Строки плагинов", "kit-plugin-rows.png"),
        ("UI Kit · Строки настроек", "kit-settings-rows.png"),
        ("Идеи · свободный холст", "ideas.png"),
    ]
    for node_name, file_name in preview_frames:
        run_cli(["export", str(OUT), "--node", node_name, "--out", str(PREVIEWS / file_name), "--format", "png"])
    print(f"Rendered {len(preview_frames)} previews to {PREVIEWS}")


if __name__ == "__main__":
    build(no_preview="--no-preview" in sys.argv)

#!/usr/bin/env python3
"""Build docs/design/milly-ui.figcraft with figcraft-cli.

The file shows Milly as it looks today: the main workspace, the unified
Settings screens, the Windows / Linux / macOS / Android shell profiles, motion
profiles and the UI kit. All colours are variable-bound to `Milly Theme`
(Light / Dark), and each desktop/platform frame is rendered to previews/.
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
# Theme variables: (Light, Dark), following native/assets/styles/tokens
# ---------------------------------------------------------------------------

COLORS = {
    "bg/canvas": ("#ffffff", "#090b11"),
    "bg/editor": ("#ffffff", "#0f131a"),
    "bg/surface": ("#fcfcfc", "#14181f"),
    "bg/raised": ("#f7f7f7", "#1b1f28"),
    "bg/overlay": ("#f0f0f0", "#262b36"),
    "bg/subtle": ("#f5f5f5", "#1a1f29"),
    "border/subtle": ("#efefef", "#252a34"),
    "border/default": ("#e6e6e6", "#30353f"),
    "border/strong": ("#d0d4dc", "#3f4550"),
    "text/primary": ("#1a1a1a", "#eaeaea"),
    "text/secondary": ("#333333", "#cccccc"),
    "text/tertiary": ("#666666", "#999999"),
    "text/muted": ("#999999", "#666666"),
    "text/on-accent": ("#ffffff", "#ffffff"),
    "text/accent": ("#1471eb", "#6aa2f3"),
    "icon/primary": ("#333333", "#cccccc"),
    "icon/secondary": ("#525252", "#b3b3b3"),
    "icon/muted": ("#808080", "#b3b3b3"),
    "icon/faint": ("#b3b3b3", "#808080"),
    "icon/accent": ("#1471eb", "#6aa2f3"),
    "accent": ("#1471eb", "#4b8ff0"),
    "accent/subtle": ("#dceafc", "#1f3354"),
    "accent/border": ("#a8c7f5", "#3d5f91"),
    "success": ("#0a8f08", "#5fe05b"),
    "success/subtle": ("#e6f9e6", "#16351c"),
    "danger": ("#e03424", "#ff6b5b"),
    "danger/subtle": ("#ffe7e4", "#3d1d1d"),
    "warning": ("#b26a00", "#f0b64a"),
    "warning/subtle": ("#fff3db", "#3c2f16"),
    "switch/off": ("#d0d4dc", "#3f4550"),
    "tile/blue": ("#dfebfb", "#152f51"),
    "tile/blue/ink": ("#1c5197", "#86b1e9"),
    "tile/purple": ("#eedffb", "#341650"),
    "tile/purple/ink": ("#5c1e95", "#ba88e7"),
    "tile/green": ("#ddfedc", "#10570f"),
    "tile/green/ink": ("#12a210", "#7ff27d"),
    "tile/orange": ("#feeedc", "#5e2f08"),
    "tile/orange/ink": ("#ab5707", "#f6ba79"),
    "tile/teal": ("#e0fbf8", "#165049"),
    "tile/teal/ink": ("#1e9487", "#89e7dc"),
    "tile/pink": ("#fbdfed", "#501633"),
    "tile/pink/ink": ("#951e59", "#e788b7"),
    "tile/neutral": ("#f5f5f5", "#1a1f29"),
    "tile/neutral/ink": ("#333333", "#cccccc"),
    "window/close-hover": ("#ff3c29", "#ff3c29"),
    "window/close-active": ("#e63524", "#e63524"),
    "scrim": ("#e8e8e8", "#07090e"),
    "traffic/red": ("#ff5f57", "#ff5f57"),
    "traffic/yellow": ("#febc2e", "#febc2e"),
    "traffic/green": ("#28c840", "#28c840"),
}

TOKEN_VALUES = [
    ("bg/canvas", "фон диалогов и карточек"),
    ("bg/editor", "фон редактора"),
    ("bg/surface", "поверхность, шапка"),
    ("bg/raised", "боковые панели"),
    ("bg/overlay", "hover / вторичные кнопки"),
    ("bg/subtle", "карточки настроек"),
    ("border/subtle", "мягкая граница"),
    ("border/default", "граница полей"),
    ("text/primary", "основной текст"),
    ("text/secondary", "вторичный текст"),
    ("text/tertiary", "описания"),
    ("text/muted", "приглушённый текст"),
    ("accent", "акцент и выбранное"),
    ("accent/subtle", "подложка выбранного"),
    ("success", "успех / включено"),
    ("danger", "ошибка / закрыть"),
    ("tile/blue", "плитка плагина · синяя"),
    ("tile/purple", "плитка плагина · фиолетовая"),
    ("tile/green", "плитка плагина · зелёная"),
    ("tile/orange", "плитка плагина · оранжевая"),
]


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
    size=14,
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
    elif children:
        # Convenience: any frame with children is an auto-layout container.
        props["layout"] = "vertical"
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


def hdivider():
    return frame("Divider", h=1, sizing_h="fill", fill="border/subtle")


def vdivider(name="Divider", *, h=None):
    node = rect(name, "border/subtle", w=1)
    if h is not None:
        node["height"] = h
    return node


def icon_tile(glyph, *, size=32, fill="tile/blue", ink="tile/blue/ink", font=15):
    return frame(
        f"Icon · {glyph}",
        [text("Glyph", glyph, size=font, weight=600, color=ink)],
        w=size,
        h=size,
        layout="horizontal",
        main="center",
        cross="center",
        fill=fill,
        radius=6,
    )


def glyph(glyph_text, *, size=14, color="icon/secondary", w=None, weight=400):
    node = text("Icon", glyph_text, size=size, weight=weight, color=color)
    if w is not None:
        node["width"] = w
    return node


def icon_button(glyph_text, label=None, *, size=32, active=False, color=None, bg=None, glyph_size=16):
    return frame(
        f"Icon button · {label or glyph_text}",
        [text("Glyph", glyph_text, size=glyph_size, color=color or ("icon/accent" if active else "icon/secondary"))],
        w=size,
        h=size,
        layout="horizontal",
        main="center",
        cross="center",
        fill=bg or ("accent/subtle" if active else "none"),
        radius=8,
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


def button(label, variant="secondary", *, glyph_text=None, w=None, h=36, size=14):
    fills = {
        "primary": "accent",
        "secondary": "bg/overlay",
        "ghost": "none",
        "danger": "danger",
        "soft": "accent/subtle",
    }
    tones = {
        "primary": "text/on-accent",
        "secondary": "text/secondary",
        "ghost": "text/tertiary",
        "danger": "text/on-accent",
        "soft": "accent",
    }
    children = []
    if glyph_text:
        children.append(text("Glyph", glyph_text, size=size - 1, color=tones[variant]))
    children.append(text("Label", label, size=size, weight=500, color=tones[variant]))
    node = row(
        f"Button · {label}",
        children,
        h=h,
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


def field(value, *, placeholder=False, w=None, fill_width=False, align=None):
    node = row(
        "Field",
        [
            text(
                "Value",
                value,
                size=13,
                color="text/muted" if placeholder else "text/primary",
                fill=fill_width or w is None,
                align=align,
            )
        ],
        h=32,
        pad=[0, 8, 0, 8],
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
            text("Chevron", "⌄", size=13, color="text/tertiary"),
        ],
        h=32,
        pad=[0, 8, 0, 8],
        gap=4,
        fill="bg/surface",
        stroke="border/default",
        radius=8,
        sizing_h="fill" if w is None else None,
    )
    if w is not None:
        node["width"] = w
    return node


def segmented(options, active, *, size=13):
    items = []
    for i, option in enumerate(options):
        selected = i == active
        items.append(
            frame(
                f"Segment · {option}",
                [text("Label", option, size=size, weight=500, color="text/on-accent" if selected else "text/tertiary")],
                h=26,
                pad=[0, 10, 0, 10],
                layout="horizontal",
                main="center",
                cross="center",
                fill="accent" if selected else "none",
                radius=6,
            )
        )
    return row("Segmented", items, h=30, pad=[2, 2, 2, 2], gap=2, fill="bg/surface", stroke="border/default", radius=8)


def tab_segmented(options, active):
    return segmented(options, active, size=13)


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
        [text("Tag label", label, size=11.5, weight=500, color=color)],
        h=22,
        pad=[0, 8, 0, 8],
        layout="horizontal",
        main="center",
        cross="center",
        fill=fill,
        stroke="border/default" if tone == "outline" else None,
        radius=11,
    )


def search_field(placeholder, *, w=None, query=None):
    children = [
        glyph("⌕", size=15, color="icon/faint"),
        text("Placeholder" if not query else "Query", query or placeholder, size=13, color="text/muted" if not query else "text/primary", fill=True),
    ]
    if query:
        children.append(glyph("✕", size=12, color="icon/faint"))
    node = row(
        "Search field · settings",
        children,
        h=28,
        pad=[0, 8, 0, 8],
        gap=6,
        fill="bg/surface",
        stroke="border/default",
        radius=8,
        sizing_h="fill" if w is None else None,
    )
    if w is not None:
        node["width"] = w
    return node


def settings_row(label, desc, control, *, error=None, row_tag=None):
    if row_tag:
        first = row(
            "Label row",
            [
                text("Label", label, size=14, weight=400, color="text/primary", fill=True),
                tag(row_tag[0], row_tag[1]),
            ],
            gap=8,
            sizing_h="fill",
        )
    else:
        first = text("Label", label, size=14, weight=400, color="text/primary", fill=True)
    parts = [first]
    if desc:
        parts.append(text("Description", desc, size=12, color="text/tertiary", fill=True, line_height=16))
    if error:
        parts.append(text("Error", error, size=12, color="danger", fill=True))
    text_col = col("Text", parts, gap=2, sizing_h="fill")
    return row(f"Setting · {label}", [text_col, control], pad=[11, 0, 11, 0], gap=16, sizing_h="fill")


def block(title, rows, *, pad=None):
    items = []
    for i, row_node in enumerate(rows):
        if i:
            items.append(hdivider())
        items.append(row_node)
    card = col(
        "Block card",
        items,
        pad=pad or [0, 12, 0, 12],
        fill="bg/subtle",
        radius=12,
        sizing_h="fill",
    )
    children = []
    if title:
        children.append(
            frame(
                "Block title row",
                [text("Block title", title, size=14, weight=600, color="text/primary", fill=True)],
                pad=[12, 8, 4, 8],
                sizing_h="fill",
            )
        )
    children.append(card)
    return col(f"Block · {title or 'Card'}", children, sizing_h="fill")


def intro_card(desc, actions=None):
    children = [text("Intro desc", desc, size=12.5, color="text/tertiary", fill=True, line_height=18)]
    if actions:
        children.append(row("Intro actions", actions, gap=8, wrap=True, sizing_h="fill"))
    return col(
        "Intro card",
        children,
        pad=[12, 12, 12, 12],
        gap=10,
        fill="bg/subtle",
        radius=12,
        sizing_h="fill",
    )


def plugin_toggle_row(name, desc, glyph_text, fill, ink, *, state=("Включён", "success"), on=True, settings_button=False, error=None):
    text_parts = [
        row(
            "Plugin title row",
            [
                text("Plugin name", name, size=14, weight=500, color="text/primary", fill=True),
                tag(state[0], state[1]),
            ],
            gap=8,
            sizing_h="fill",
        ),
        text("Plugin description", desc, size=12, color="text/tertiary", fill=True, line_height=16),
    ]
    if error:
        text_parts.append(text("Plugin error", error, size=12, color="danger", fill=True))
    text_col = col("Text", text_parts, gap=2, sizing_h="fill")
    controls = [
        icon_tile(glyph_text, size=32, fill=fill, ink=ink, font=15),
        text_col,
    ]
    controls.append(switch(on))
    if settings_button:
        controls.append(button("Настройки", "secondary", glyph_text="⚙", h=32, size=13))
    return row(f"Plugin row · {name}", controls, pad=[10, 0, 10, 0], gap=12, sizing_h="fill")


def plugin_install_row(name, desc, glyph_text, fill, ink, *, tag_label="Не установлен", button_label="Установить"):
    text_col = col(
        "Text",
        [
            row(
                "Plugin title row",
                [
                    text("Plugin name", name, size=14, weight=500, color="text/primary", fill=True),
                    tag(tag_label, "muted"),
                ],
                gap=8,
                sizing_h="fill",
            ),
            text("Plugin description", desc, size=12, color="text/tertiary", fill=True, line_height=16),
        ],
        gap=2,
        sizing_h="fill",
    )
    return row(
        f"Plugin row · {name}",
        [icon_tile(glyph_text, size=32, fill=fill, ink=ink, font=15), text_col, button(button_label, "secondary", w=96, h=32, size=13)],
        pad=[10, 0, 10, 0],
        gap=12,
        sizing_h="fill",
    )


def plugin_overview_row(name, desc, glyph_text, fill, ink, *, state=("Включён", "success"), on=True):
    text_col = col(
        "Overview text",
        [
            row(
                "Overview title row",
                [
                    text("Plugin title", name, size=16, weight=600, color="text/primary"),
                    tag(state[0], state[1]),
                ],
                gap=10,
            ),
            text("Plugin description", desc, size=12, color="text/tertiary", fill=True, line_height=16),
        ],
        gap=4,
        sizing_h="fill",
    )
    return row(
        f"Plugin overview · {name}",
        [icon_tile(glyph_text, size=40, fill=fill, ink=ink, font=19), text_col, switch(on)],
        pad=[12, 0, 12, 0],
        gap=12,
        sizing_h="fill",
    )


def stepper(value="100"):
    return row(
        "Stepper",
        [
            icon_button("−", "Уменьшить", size=28),
            field(str(value), w=56, align="center"),
            icon_button("+", "Увеличить", size=28),
        ],
        gap=4,
    )


def color_field(hex_value, swatch="accent"):
    return row(
        "Accent color field",
        [rect("Swatch", swatch, w=20, h=20, radius=4, stroke="border/default"), text("Value", hex_value, size=13, color="text/primary", fill=True)],
        h=32,
        pad=[0, 8, 0, 8],
        gap=6,
        fill="bg/surface",
        stroke="border/default",
        radius=8,
        w=186,
    )


# ---------------------------------------------------------------------------
# Settings navigation and shell
# ---------------------------------------------------------------------------

SETTINGS_NAV = [
    ("Интерфейс", "◐"),
    ("Редактор", "✎"),
    ("Чтение", "▤"),
    ("Данные", "▱"),
    ("Анализ", "⁂"),
    ("История", "↺"),
    ("Корзина", "⌫"),
    ("Синхронизация", "☁"),
    ("ИИ-агенты", "⌘"),
    ("Горячие клавиши", "⌨"),
    ("Система", "⏻"),
    ("Плагины", "◈"),
]

def nav_row(label, icon, active=False, *, height=32):
    return row(
        f"Nav · {label}",
        [
            text("Nav icon", icon, size=13, color="icon/accent" if active else "icon/muted", width=20),
            text(
                "Nav label",
                label,
                size=13,
                weight=400,
                color="text/accent" if active else "text/secondary",
                fill=True,
            ),
        ],
        h=height,
        pad=[0, 6, 0, 6],
        gap=6,
        fill="accent/subtle" if active else "none",
        radius=6,
        sizing_h="fill",
    )


def settings_sidebar(active, *, query="", compact=False):
    items = [
        frame("Search wrapper", [search_field("Поиск по настройкам", query=query or None)], pad=[4, 8, 4, 8], sizing_h="fill"),
        frame(
            "Group caption row",
            [text("Group caption", "Настройки", size=11, weight=600, color="text/tertiary", fill=True)],
            pad=[4, 6, 2, 6],
            sizing_h="fill",
        ),
    ]
    for label, icon in SETTINGS_NAV:
        items.append(nav_row(label, icon, active == label, height=48 if compact else 32))
    return col(
        "Sidebar",
        items,
        w=412 if compact else 224,
        sizing_v="fill",
        pad=[8, 8, 8, 8],
        gap=2,
        fill="bg/raised",
    )


def settings_shell(name, active, detail, *, dark=False, x=0, y=0, query="", height=960):
    body_h = height - 49
    header = row(
        "Settings header",
        [
            text("Title", "Настройки", size=16, weight=600, color="text/primary", fill=True),
            icon_button("✕", "Закрыть настройки"),
        ],
        h=48,
        pad=[0, 16, 0, 16],
        gap=8,
        sizing_h="fill",
        cross="center",
    )
    body = row(
        "Settings body",
        [
            settings_sidebar(active, query=query),
            vdivider("Sidebar divider", h=body_h),
            col("Detail pane", detail, sizing_h="fill", sizing_v="fill", pad=[0, 0, 12, 12], gap=0, fill="bg/canvas"),
        ],
        sizing_h="fill",
        sizing_v="fill",
        cross="min",
    )
    return frame(
        name,
        [header, hdivider(), body],
        w=1120,
        h=height,
        x=x,
        y=y,
        layout="vertical",
        fill="bg/canvas",
        stroke="border/default",
        radius=12,
        clip=True,
    )


# ---------------------------------------------------------------------------
# Settings detail pages
# ---------------------------------------------------------------------------


def interface_detail():
    display_rows = [
        settings_row(
            "Масштаб интерфейса, %",
            "Ctrl + колесо мыши, Ctrl + 0 — 100%",
            stepper("100"),
        ),
        settings_row("Тема", None, dropdown("Светлая", w=186)),
        settings_row(
            "Контраст",
            "Высокий контраст усиливает текст, значки и границы для яркого света и слабого зрения",
            segmented(["Обычный", "Высокий контраст"], 0),
        ),
        settings_row("Язык", None, dropdown("Автоматически", w=186)),
        settings_row(
            "Плотность интерфейса",
            "Комфортная сохраняет обычные отступы; компактная масштабирует отступы и элементы управления до 90%",
            segmented(["Комфортная", "Компактная"], 0),
        ),
        settings_row(
            "Домашняя страница",
            "Заметка для кнопки с домиком в этой базе; пусто — кнопки нет",
            field("", w=186),
        ),
        settings_row(
            "Цвет акцента",
            "Цвет в формате #rrggbb, например #e05a2b — выберите в палитре или введите значение",
            color_field("#1471EB"),
        ),
        settings_row(
            "Анимации",
            "Плавное появление диалогов, панелей и вкладок, переключатели, режим фокуса и переходы в графе. Если выключить, всё меняется сразу",
            switch(True),
        ),
        settings_row(
            "Характер движения",
            "Задаёт темп и глубину переходов: собранный — быстрее и короче, мягкий — спокойнее и глубже",
            segmented(["Собранный", "Сбалансированный", "Мягкий"], 1),
        ),
    ]
    fonts_rows = [
        settings_row("Шрифт", None, dropdown("Inter", w=186)),
        settings_row("Вес шрифта", "Жирный текст и заголовки не меняются", dropdown("Обычный", w=186)),
        settings_row("Размер шрифта", None, field("14", w=186, align="center")),
    ]
    return [
        frame("Intro wrapper", [intro_card("Выберите тему, масштаб, акцент и характер движения. Шрифт интерфейса общий с заметками.", [button("Экспортировать стартовую тему", "secondary")])], pad=[12, 12, 0, 12], sizing_h="fill"),
        frame("Display block wrapper", [block("Отображение", display_rows)], pad=[0, 0, 0, 12], sizing_h="fill"),
        frame("Fonts block wrapper", [block("Шрифты", fonts_rows)], pad=[0, 0, 0, 12], sizing_h="fill"),
    ]


BUILTIN_PLUGIN_ROWS = [
    ("Базы", "Показывает файлы .base и блоки баз как таблицы с фильтрами.", "▦", "tile/blue", "tile/blue/ink", True, False),
    ("Ежедневные заметки", "Открывает сегодняшнюю ежедневную заметку или создаёт новую.", "▣", "tile/blue", "tile/blue/ink", True, False),
    ("Mermaid", "Рисует блоки Mermaid как диаграммы.", "⁂", "tile/green", "tile/green/ink", True, False),
    ("Math", "Рендерит блоки формул LaTeX в заметках.", "∑", "tile/teal", "tile/teal/ink", True, False),
    ("Dataview", "Выполняет запросы Dataview и показывает результат таблицей.", "▤", "tile/purple", "tile/purple/ink", True, False),
    ("Диктовка", "Голосовой ввод и распознавание речи для заметок.", "◉", "tile/pink", "tile/pink/ink", True, True),
    ("Читалка", "Чтение книг и поддерживаемых форматов документов внутри Milly.", "▭", "tile/orange", "tile/orange/ink", True, True),
]


def plugins_builtin_detail():
    rows = [
        settings_row(
            "Поиск по плагинам и настройкам",
            "Ищите по названию, id, описанию плагина или его настройкам",
            field("", w=220),
        )
    ]
    for name, desc, glyph_text, fill, ink, on, has_settings in BUILTIN_PLUGIN_ROWS:
        rows.append(
            plugin_toggle_row(
                name,
                desc,
                glyph_text,
                fill,
                ink,
                state=("Включён", "success") if on else ("Отключён", "muted"),
                on=on,
                settings_button=has_settings and on,
            )
        )
    return [
        frame("Tabs wrapper", [row("Plugin scope tabs", [tab_segmented(["Встроенные", "Сторонние"], 0)])], pad=[12, 8, 8, 8], sizing_h="fill"),
        frame("Intro wrapper", [intro_card("Включайте и выключайте встроенные возможности Milly. Настройки плагина открываются на его странице по кнопке «Настройки» в строке плагина.", [button("Перезагрузить плагины", "secondary")])], pad=[12, 0, 0, 12], sizing_h="fill"),
        frame("Builtin list wrapper", [block("Встроенные плагины", rows)], pad=[0, 0, 0, 12], sizing_h="fill"),
    ]


THIRDPARTY_ROWS = [
    ("Kanban", "Канбан-доски поверх заметок и свойств. · Каталог", "▥", "tile/blue", "tile/blue/ink", True, True),
    ("Style Settings", "Настройка тем и оформления без правки файлов. · Каталог", "◐", "tile/purple", "tile/purple/ink", True, True),
    ("Lua Demo", "Пример Lua-пака из базы: команда и приветствие. · Папка разработчика", "◆", "tile/teal", "tile/teal/ink", False, False),
]


def plugins_thirdparty_detail():
    rows = [
        settings_row(
            "Поиск по плагинам и настройкам",
            "Ищите по названию, id, описанию плагина или его настройкам",
            field("", w=220),
        )
    ]
    for name, desc, glyph_text, fill, ink, on, has_settings in THIRDPARTY_ROWS:
        rows.append(
            plugin_toggle_row(
                name,
                desc,
                glyph_text,
                fill,
                ink,
                state=("Включён", "success") if on else ("Отключён", "muted"),
                on=on,
                settings_button=has_settings and on,
            )
        )
    rows.extend(
        [
            plugin_install_row("GitPack", "Плагин, установленный из GitHub-релиза. · GitHub", "◇", "tile/orange", "tile/orange/ink"),
            plugin_install_row("Calendar", "Календарь заметок и событий из свойств. · Каталог", "▦", "tile/teal", "tile/teal/ink"),
        ]
    )
    return [
        frame("Scope tabs wrapper", [row("Plugin scope tabs", [tab_segmented(["Встроенные", "Сторонние"], 1)])], pad=[12, 8, 6, 8], sizing_h="fill"),
        frame("Third-party tabs wrapper", [row("Third-party tabs", [tab_segmented(["Доступные", "Дополнительно"], 0)])], pad=[12, 0, 6, 8], sizing_h="fill"),
        frame("Intro wrapper", [intro_card("Включайте доступные плагины, устанавливайте новые из каталога или GitHub и управляйте источниками.", [button("Обновить каталог", "secondary"), button("Перезагрузить плагины", "secondary")])], pad=[12, 0, 0, 12], sizing_h="fill"),
        frame("Third-party list wrapper", [block("Доступные плагины", rows)], pad=[0, 0, 0, 12], sizing_h="fill"),
    ]


def plugins_advanced_detail():
    catalog_rows = [
        settings_row("URL каталога", "JSON-каталог по HTTPS", field("https://example.com/catalog.json", w=220)),
        settings_row("Доверенный minisign-ключ", "Публичный ключ для проверки пакетов плагинов · Пусто — используется встроенный ключ каталога Milly", field("", w=220)),
        settings_row("Требовать подписи", "Отклонять неподписанные пакеты из каталога", switch(True)),
        settings_row(
            "Папка пака разработчика",
            "Локальная папка с одним Lua-паком (manifest.toml внутри) или несколькими папками паков; загружается для разработки, не фиксируется в plugins.lock и не кэшируется. Пусто — выключено.",
            field("", w=220),
        ),
        settings_row("Обновить каталог", None, button("Обновить каталог", "secondary", w=160, h=32, size=13)),
        settings_row("Состояние", None, text("Status", "Каталог актуален", size=12, color="text/muted")),
    ]
    github_rows = [
        settings_row("Репозиторий GitHub", "owner/repo или https://github.com/owner/repo", field("32odin/milly-extra", w=220)),
        settings_row("Токен GitHub", "Необязателен для открытых репозиториев; нужен для закрытых. Хранится зашифрованным на этом устройстве.", field("••••••••", w=220)),
        settings_row("GitHub", None, button("Проверить репозиторий", "secondary", w=190, h=32, size=13)),
    ]
    return [
        frame("Scope tabs wrapper", [row("Plugin scope tabs", [tab_segmented(["Встроенные", "Сторонние"], 1)])], pad=[12, 8, 6, 8], sizing_h="fill"),
        frame("Third-party tabs wrapper", [row("Third-party tabs", [tab_segmented(["Доступные", "Дополнительно"], 1)])], pad=[12, 0, 6, 8], sizing_h="fill"),
        frame("Intro wrapper", [intro_card("Включайте доступные плагины, устанавливайте новые из каталога или GitHub и управляйте источниками.", [button("Обновить каталог", "secondary"), button("Перезагрузить плагины", "secondary")])], pad=[12, 0, 0, 12], sizing_h="fill"),
        frame("Catalog block wrapper", [block("Каталог и источники", catalog_rows)], pad=[0, 0, 0, 12], sizing_h="fill"),
        frame("GitHub block wrapper", [block("GitHub", github_rows)], pad=[0, 0, 0, 12], sizing_h="fill"),
    ]


def plugin_kanban_detail():
    overview = [
        plugin_overview_row(
            "Kanban",
            "Канбан-доски поверх заметок и свойств. · Каталог",
            "▥",
            "tile/blue",
            "tile/blue/ink",
        ),
        settings_row(
            "Поиск настроек",
            "Ищите по названию, ключу, группе, плагину или описанию",
            field("", w=220),
        ),
    ]
    settings = block(
        "Настройки",
        [
            settings_row("Папка досок", "Где Kanban ищет файлы .kanban", field(".milly/kanban", w=220)),
            settings_row("Показывать выполненные", "Оставлять закрытые карточки на доске", switch(True)),
            settings_row("Группировать по статусу", "Раскладывать карточки по колонкам из свойства status", switch(True)),
            settings_row("Сортировка по умолчанию", "Порядок карточек без явной сортировки", dropdown("По приоритету", w=170)),
            settings_row("Ширина колонки, px", "Минимальная ширина одной колонки", field("240", w=96, align="center")),
            settings_row("Лимит карточек", "Максимум карточек на одной доске", field("200", w=96, align="center")),
        ],
    )
    details = block(
        "Сведения",
        [
            settings_row("Идентификатор", "community.kanban · Каталог", text("Value", "1.4.0", size=12, color="text/muted")),
            settings_row("Состояние", "Плагин загружен и включён в этой базе", tag("Активен", "success")),
            settings_row("Разрешения", "Чтение и запись заметок", text("Value", "Заметки", size=12, color="text/muted")),
        ],
    )
    return [
        frame(
            "Breadcrumbs wrapper",
            [
                row(
                    "Breadcrumbs",
                    [
                        row("Crumb button", [text("Label", "Доступные", size=12, color="text/secondary")], h=24, pad=[0, 8, 0, 8], fill="bg/overlay", radius=6),
                        text("Crumb separator", "›", size=12, color="text/muted"),
                        text("Crumb current", "Kanban", size=12, weight=600, color="text/tertiary"),
                    ],
                    gap=6,
                )
            ],
            pad=[12, 8, 0, 12],
            sizing_h="fill",
        ),
        frame("Overview wrapper", [block("", overview)], pad=[12, 0, 0, 12], sizing_h="fill"),
        frame("Plugin settings wrapper", [settings], pad=[0, 0, 0, 12], sizing_h="fill"),
        frame("Plugin details wrapper", [details], pad=[0, 0, 0, 12], sizing_h="fill"),
        frame(
            "Note wrapper",
            [text("Note", "Настройки добавлены самим плагином и показываются только в меню настроек этого плагина. В общем списке настроек приложения их нет; плагин без своих настроек кнопку «Настройки» не показывает.", size=12, color="text/tertiary", fill=True)],
            pad=[6, 12, 0, 12],
            sizing_h="fill",
        ),
    ]


def plugin_dictation_detail():
    overview = [
        plugin_overview_row(
            "Диктовка",
            "Голосовой ввод и распознавание речи для заметок. · Встроенный",
            "◉",
            "tile/pink",
            "tile/pink/ink",
        ),
        settings_row(
            "Файлы моделей",
            "Установлено, занимают 148 МБ. Начать диктовку — Ctrl + Shift + D.",
            button("Удалить модели", "secondary", w=150, h=32, size=13),
        ),
    ]
    settings = block(
        "Диктовка",
        [
            settings_row(
                "Модель",
                "Лёгкая быстрее и подходит для слабых компьютеров. Точная расставляет знаки препинания и лучше понимает речь.",
                segmented(["Лёгкая", "Точная"], 1),
            ),
            settings_row(
                "Источник звука",
                "Звук компьютера — чтобы записывать созвоны и видео. Работает на Windows, macOS 14.6 и новее и Linux с PulseAudio или PipeWire.",
                dropdown("Микрофон", w=170),
            ),
            settings_row(
                "Микрофон",
                "Список обновляется сам, когда подключаете или отключаете устройство.",
                dropdown("Как в системе", w=170),
            ),
            settings_row(
                "Показывать кнопку диктовки в заметках",
                "Показывает кнопку диктовки в углу заметок; во время диктовки её сменяют кнопки записи",
                switch(True),
            ),
        ],
    )
    details = block(
        "Сведения",
        [
            settings_row("Идентификатор", "milly.speech · Встроенный", text("Value", "0.6.3", size=12, color="text/muted")),
            settings_row("Состояние", "Плагин загружен и включён в этой базе", tag("Активен", "success")),
            settings_row("Разрешения", "Микрофон", text("Value", "Микрофон", size=12, color="text/muted")),
        ],
    )
    return [
        frame(
            "Breadcrumbs wrapper",
            [
                row(
                    "Breadcrumbs",
                    [
                        row("Crumb button", [text("Label", "Встроенные", size=12, color="text/secondary")], h=24, pad=[0, 8, 0, 8], fill="bg/overlay", radius=6),
                        text("Crumb separator", "›", size=12, color="text/muted"),
                        text("Crumb current", "Диктовка", size=12, weight=600, color="text/tertiary"),
                    ],
                    gap=6,
                )
            ],
            pad=[12, 8, 0, 12],
            sizing_h="fill",
        ),
        frame("Intro wrapper", [intro_card("Выберите модель распознавания, источник звука и микрофон для голосового ввода.")], pad=[12, 0, 0, 12], sizing_h="fill"),
        frame("Overview wrapper", [block("", overview)], pad=[0, 0, 0, 12], sizing_h="fill"),
        frame("Plugin settings wrapper", [settings], pad=[0, 0, 0, 12], sizing_h="fill"),
        frame("Plugin details wrapper", [details], pad=[0, 0, 0, 12], sizing_h="fill"),
        frame(
            "Note wrapper",
            [text("Note", "Настройки принадлежат встроенному плагину «Диктовка» и открываются из его строки в разделе «Плагины → Встроенные». В основном меню настроек приложения отдельной страницы «Диктовка» нет.", size=12, color="text/tertiary", fill=True)],
            pad=[6, 12, 0, 12],
            sizing_h="fill",
        ),
    ]


def search_detail():
    hit = lambda label: row(
        f"Search hit · {label}",
        [glyph("⌕", size=13, color="icon/faint"), text("Hit label", label, size=14, color="text/primary", fill=True)],
        h=32,
        pad=[0, 6, 0, 6],
        gap=6,
        radius=6,
        sizing_h="fill",
    )
    return [
        frame(
            "Results heading",
            [text("Section heading", "Интерфейс", size=11, weight=600, color="text/tertiary", fill=True)],
            pad=[12, 8, 2, 12],
            sizing_h="fill",
        ),
        frame(
            "Interface results",
            [col("Results", [hit("Шрифт"), hit("Вес шрифта"), hit("Размер шрифта")], gap=2, sizing_h="fill")],
            pad=[0, 12, 10, 24],
            sizing_h="fill",
        ),
        frame(
            "Results heading 2",
            [text("Section heading", "Редактор", size=11, weight=600, color="text/tertiary", fill=True)],
            pad=[4, 8, 2, 12],
            sizing_h="fill",
        ),
        frame(
            "Editor results",
            [col("Results", [hit("Шрифт"), hit("Вес шрифта"), hit("Размер шрифта"), hit("Межстрочный интервал")], gap=2, sizing_h="fill")],
            pad=[0, 12, 10, 24],
            sizing_h="fill",
        ),
    ]


# ---------------------------------------------------------------------------
# Main application frames
# ---------------------------------------------------------------------------


def window_controls():
    btn = lambda glyph_text, close=False: frame(
        "Window control · close" if close else f"Window control · {glyph_text}",
        [text("Glyph", glyph_text, size=12, color="icon/primary" if not close else "icon/secondary")],
        w=46,
        h=40,
        layout="horizontal",
        main="center",
        cross="center",
        fill="none",
    )
    return row("Window controls", [btn("—"), btn("▢"), btn("✕", close=True)], gap=0)


def macos_titlebar():
    dots = row(
        "Traffic lights",
        [
            rect("Close", "traffic/red", w=12, h=12, radius=6),
            rect("Minimize", "traffic/yellow", w=12, h=12, radius=6),
            rect("Zoom", "traffic/green", w=12, h=12, radius=6),
        ],
        gap=8,
    )
    return frame(
        "macOS native title bar",
        [dots, spacer(), text("Window title", "Milly", size=13, weight=600, color="text/secondary"), spacer("Spacer right", h=1)],
        h=30,
        pad=[0, 14, 0, 14],
        gap=0,
        layout="horizontal",
        cross="center",
        fill="bg/raised",
        sizing_h="fill",
    )


def tab_button(title, *, active=False, width=150):
    children = [text("Tab title", title, size=13, color="text/primary" if active else "text/tertiary", fill=True)]
    if active:
        children.append(glyph("✕", size=11, color="icon/faint"))
    return frame(
        f"Tab · {title}" + (" (active)" if active else ""),
        children,
        w=width,
        h=40,
        layout="horizontal",
        cross="center",
        pad=[0, 12, 0, 8],
        gap=6,
        fill="bg/editor" if active else "none",
        stroke="border/subtle" if active else None,
        radius=10,
    )


def app_titlebar(platform, *, panel_open=False):
    own = platform in ("windows", "linux")
    tasks = row(
        "Tabs",
        [tab_button("Полевые заметки", active=True, width=164), tab_button("Идеи", active=False, width=120), spacer(), icon_button("✛", "Новая вкладка", color="icon/secondary"), icon_button("⌄", "Все вкладки", color="icon/secondary")],
        h=40,
        gap=4,
        sizing_h="fill",
    )
    menu = row(
        "Titlebar menu",
        [icon_button("▣", "Окна"), icon_button("◫", "Правая панель")],
        gap=2,
        pad=[4, 6, 4, 6],
    )
    children = [tasks, menu]
    if own:
        children.append(frame("Window controls inset", w=138, h=40, fill="none"))
        children.append(window_controls())
    return frame("Titlebar", children, h=40, gap=0, layout="horizontal", fill="bg/surface", sizing_h="fill", cross="center")


def rail_column(*, height=760, mobile=False):
    width = 48 if mobile else 40
    header_h = 48 if mobile else 40
    button = 40 if mobile else 32
    tools = [
        icon_button("⌕", "Поиск по базе", size=button, glyph_size=17),
        icon_button("⌂", "Домой", size=button, glyph_size=17),
        icon_button("⁂", "Граф связей", size=button, glyph_size=16),
        icon_button("▦", "Лента заметок", size=button, glyph_size=15),
    ]
    return col(
        "Rail",
        [
            frame("Rail header", [icon_button("◧", "Скрыть боковую панель", size=button, glyph_size=16)], h=header_h, layout="horizontal", main="center", cross="center", sizing_h="fill"),
            hdivider(),
            col("Rail tools", tools, gap=4, pad=[0, 4, 8, 4], sizing_h="fill"),
        ],
        w=width,
        h=height,
        fill="bg/raised",
        gap=0,
        cross="center",
    )


def file_tree_sidebar(*, height=760, mobile=False):
    row_h = 48 if mobile else 32
    toolbar_icon = 40 if mobile else 24
    search_h = 40 if mobile else 28

    def folder(label):
        return row(
            f"Folder · {label}",
            [glyph("›", size=13, color="icon/muted"), text("Name", label, size=14 if mobile else 13, color="text/secondary", fill=True)],
            h=row_h,
            pad=[0, 8, 0, 8],
            gap=6,
            radius=6,
            sizing_h="fill",
        )

    def note(label, *, active=False, indent=30):
        return frame(
            f"Note · {label}" + (" (active)" if active else ""),
            [
                frame(
                    "Note row",
                    [
                        frame("Indent", w=indent if not active else 0, h=1, fill="none"),
                        text("Note title", label, size=14 if mobile else 13, color="text/accent" if active else "text/secondary", fill=True),
                    ],
                    h=row_h - 4 if mobile else 30,
                    pad=[0, 8, 0, 8],
                    gap=0,
                    fill="accent/subtle" if active else "none",
                    radius=6,
                    sizing_h="fill",
                    cross="center",
                )
            ],
            pad=[0, 6, 0, 6],
            sizing_h="fill",
        )

    toolbar = row(
        "Tree toolbar",
        [icon_button("▣", "Новая заметка", size=toolbar_icon, glyph_size=15), icon_button("▱", "Новая папка", size=toolbar_icon, glyph_size=15), icon_button("⇅", "Сортировка", size=toolbar_icon, glyph_size=15), icon_button("⌃", "Свернуть всё", size=toolbar_icon, glyph_size=15)],
        h=40 if not mobile else 48,
        pad=[0, 8, 0, 8],
        gap=4,
        sizing_h="fill",
    )
    tree = col(
        "File tree",
        [folder("Журнал"), folder("Проекты"), folder("Чтение"), folder("Исследования"), note("Полевые заметки", active=True), note("Архивные заметки", indent=30)],
        gap=2,
        pad=[0, 6, 0, 6],
        sizing_h="fill",
    )
    footer = row(
        "Sidebar footer",
        [glyph("⌃⌄", size=13, color="icon/muted"), text("Workspace", "Полевые заметки", size=14 if mobile else 13, color="text/secondary", fill=True), icon_button("⚙", "Настройки", size=32 if not mobile else 40, glyph_size=15)],
        h=48 if mobile else 40,
        pad=[0, 6, 0, 6],
        gap=6,
        sizing_h="fill",
    )
    return col(
        "Sidebar",
        [
            frame("Sidebar header (drag area)", [], h=48 if mobile else 40, sizing_h="fill"),
            hdivider(),
            toolbar,
            frame("Search wrapper", [search_field("Поиск", w=None) if not mobile else row("Search field · mobile", [glyph("⌕", size=17, color="icon/faint"), text("Placeholder", "Поиск", size=14, color="text/muted", fill=True)], h=40, pad=[0, 10, 0, 10], gap=8, fill="bg/surface", stroke="border/default", radius=8, sizing_h="fill")], pad=[4, 8, 4, 8], sizing_h="fill"),
            tree,
            hdivider(),
            footer,
        ],
        w=308 if mobile else 224,
        h=height,
        fill="bg/raised",
        gap=0,
        sizing_v="fill",
    )


def editor_page(*, compact=False):
    if compact:
        content = col(
            "Note content · compact",
            [
                text("Inline title", "Полевые заметки", size=24, weight=600, color="text/primary", fill=True, line_height=30),
                text(
                    "Paragraph",
                    "Тихое место для идей, источников и связей между ними.",
                    size=15,
                    color="text/primary",
                    fill=True,
                    line_height=24,
                ),
                row(
                    "Callout",
                    [
                        rect("Callout bar", "accent", w=2, h=58, radius=1),
                        text(
                            "Callout text",
                            "Не позволяйте инструментам мешать. Пишите в простом Markdown, связывайте заметки и позволяйте структуре проявиться.",
                            size=15,
                            color="text/primary",
                            fill=True,
                            line_height=24,
                        ),
                    ],
                    gap=12,
                    cross="min",
                    sizing_h="fill",
                ),
                text("Heading", "Нити", size=20, weight=600, color="text/primary", fill=True),
                row("Task · open", [rect("Checkbox", "none", w=14, h=14, radius=3, stroke="border/strong"), text("Task text", "Прототип чтения", size=15, color="text/primary", fill=True)], gap=8, sizing_h="fill"),
                row("Task · done", [rect("Checkbox", "accent/subtle", w=14, h=14, radius=3, stroke="accent"), text("Task text", "Сравнить модели синхронизации", size=15, color="text/tertiary", fill=True)], gap=8, sizing_h="fill"),
                row("Counter", [spacer(), text("Counter", "Слова: 19 · Символы: 116", size=12, color="text/muted")], sizing_h="fill"),
            ],
            gap=14,
            pad=[24, 12, 16, 12],
            sizing_h="fill",
        )
        return content
    table_rows = []
    headers = [("Тема", 240), ("Статус", 120), ("Следующий шаг", 240)]
    table_rows.append(
        row(
            "Table header",
            [text("Header cell", label, size=13, weight=600, color="text/secondary", width=w) for label, w in headers],
            gap=0,
            pad=[0, 0, 0, 0],
            sizing_h="fill",
        )
    )
    table_rows.append(hdivider())
    data = [
        ("Тихие интерфейсы", "text/accent", "В работе", "Прототип чтения"),
        ("Локальные заметки", "text/accent", "Исследование", "Сравнить модели синхронизации"),
    ]
    for i, (a, ac, b, c) in enumerate(data):
        if i:
            table_rows.append(hdivider())
        cells = [
            text("Cell", a, size=14, color=ac, width=240),
            text("Cell", b, size=14, color="text/secondary", width=120),
            text("Cell", c, size=14, color="text/primary", width=240),
        ]
        table_rows.append(row(f"Table row {i + 1}", cells, pad=[6, 0, 6, 0], sizing_h="fill", gap=0))
    table = col("Table", table_rows, gap=0, fill="bg/editor", stroke="border/subtle", radius=6, sizing_h="fill")
    content = col(
        "Note content",
        [
            text("Inline title", "Полевые заметки", size=28, weight=600, color="text/primary", fill=True, line_height=34),
            text(
                "Paragraph",
                "Тихое место для идей, источников и связей между ними.",
                size=16,
                color="text/primary",
                fill=True,
                line_height=27,
            ),
            row(
                "Callout",
                [
                    rect("Callout bar", "accent", w=2, h=62, radius=1),
                    text(
                        "Callout text",
                        "Не позволяйте инструментам мешать. Пишите в простом Markdown, связывайте заметки и позволяйте структуре проявиться.",
                        size=16,
                        color="text/primary",
                        fill=True,
                        line_height=27,
                    ),
                ],
                gap=12,
                cross="min",
                sizing_h="fill",
            ),
            text("Heading", "Нити", size=21, weight=600, color="text/primary", fill=True),
            table,
            row("Counter", [spacer(), text("Counter", "Слова: 19 · Символы: 116", size=12, color="text/muted")], sizing_h="fill"),
        ],
        gap=16,
        sizing_h="fill",
    )
    return row(
        "Editor column",
        [spacer("Left margin", h=1), frame("Editor column · readable width", [content], w=660, layout="vertical", gap=0), spacer("Right margin", h=1)],
        sizing_h="fill",
        sizing_v="fill",
        cross="min",
        pad=[0, 0, 0, 0],
    )


def editor_toolbar(*, compact=False):
    return row(
        "Note toolbar",
        [
            icon_button("←", "Назад", size=32),
            icon_button("→", "Вперёд", size=32, color="icon/faint"),
            spacer(),
            text("File name", "Полевые заметки.md", size=12.5, color="text/muted"),
            spacer(),
            text("Focus mode", "Режим фокуса", size=12.5, color="text/muted") if not compact else text("Focus mode", "", size=1, color="text/muted"),
            icon_button("⌕", "Поиск в заметке", size=32, glyph_size=17),
            icon_button("⋯", "Действия заметки", size=32, glyph_size=17),
        ],
        h=40,
        pad=[0, 14, 0, 14],
        gap=6,
        fill="bg/editor",
        sizing_h="fill",
    )


def app_editor_frame(name, platform="windows", *, dark=False, x=0, y=0):
    """Desktop editor window for Windows / Linux / macOS."""
    W, H = 1280, 800
    if platform == "macos":
        top = macos_titlebar()
        content_h = H - 30
    else:
        top = None
        content_h = H
    main_col = col(
        "Main column",
        [
            app_titlebar(platform),
            hdivider(),
            editor_toolbar(),
            frame("Editor scroll area", [editor_page()], sizing_h="fill", sizing_v="fill", pad=[0, 0, 0, 0], fill="bg/editor"),
        ],
        sizing_h="fill",
        sizing_v="fill",
        fill="bg/editor",
        gap=0,
    )
    body = row(
        "Workspace row",
        [rail_column(height=content_h), vdivider("Sidebar border", h=content_h), file_tree_sidebar(height=content_h), vdivider("Editor border", h=content_h), main_col],
        sizing_h="fill",
        sizing_v="fill",
        cross="min",
    )
    children = ([top] if top else []) + [body]
    return frame(
        name,
        children,
        w=W,
        h=H,
        x=x,
        y=y,
        layout="vertical",
        fill="bg/editor",
        stroke="border/default",
        radius=10,
        clip=True,
    )


def phone_shell(name, children, *, x=0, y=0):
    W, H = 412, 915
    status = row(
        "System status bar",
        [
            text("Time", "9:41", size=11, weight=600, color="text/primary"),
            spacer(),
            text("Status icons", "▂▄▆  ▰  100%", size=10, color="text/tertiary"),
        ],
        h=28,
        pad=[0, 18, 0, 18],
        gap=8,
        fill="bg/surface",
        sizing_h="fill",
    )
    gesture = frame(
        "System gesture bar",
        [rect("Home indicator", "border/strong", w=108, h=4, radius=2)],
        h=24,
        layout="horizontal",
        main="center",
        cross="center",
        fill="bg/surface",
        sizing_h="fill",
    )
    body_h = H - 28 - 24
    body = frame("Phone body", children, sizing_h="fill", sizing_v="fill", layout="vertical", clip=True)
    return frame(
        name,
        [status, body, gesture],
        w=W,
        h=H,
        x=x,
        y=y,
        layout="vertical",
        fill="bg/surface",
        stroke="border/strong",
        radius=28,
        clip=True,
    ), body_h


def android_editor_frame(x=0, y=0):
    H = 915
    titlebar = row(
        "Compact titlebar",
        [
            frame("Drawer button wrapper", [icon_button("◧", "Показать боковую панель", size=40, glyph_size=18)], pad=[0, 2, 0, 2]),
            row(
                "Tab dropdown",
                [text("Title", "Полевые заметки", size=14, color="text/primary", fill=True), glyph("⌄", size=13, color="icon/secondary")],
                h=40,
                pad=[0, 10, 0, 10],
                gap=6,
                fill="bg/surface",
                stroke="border/default",
                radius=8,
                sizing_h="fill",
            ),
            icon_button("✛", "Новая вкладка", size=40, glyph_size=18),
            icon_button("◫", "Правая панель", size=40, glyph_size=18),
        ],
        h=48,
        pad=[0, 4, 0, 4],
        gap=2,
        fill="bg/surface",
        sizing_h="fill",
    )
    toolbar = row(
        "Compact note toolbar",
        [icon_button("←", "Назад", size=36), icon_button("→", "Вперёд", size=36, color="icon/faint"), spacer(), text("File name", "Полевые заметки.md", size=12, color="text/muted"), spacer(), icon_button("⋯", "Действия заметки", size=36)],
        h=40,
        pad=[0, 8, 0, 8],
        gap=4,
        fill="bg/editor",
        sizing_h="fill",
    )
    main = col(
        "Phone main",
        [
            titlebar,
            hdivider(),
            toolbar,
            frame("Page", [editor_page(compact=True)], sizing_h="fill", sizing_v="fill", layout="vertical", fill="bg/editor"),
        ],
        sizing_h="fill",
        sizing_v="fill",
        fill="bg/editor",
        gap=0,
    )
    shell, _ = phone_shell("Платформа — Android (light)", [main], x=x, y=y)
    return shell


def android_drawer_frame(x=0, y=0):
    body_content = row(
        "Drawer + scrim",
        [
            rail_column(height=863, mobile=True),
            vdivider("Drawer border", h=863),
            file_tree_sidebar(height=863, mobile=True),
            frame("Scrim over editor", [text("Scrim hint", "", size=1, color="text/muted")], w=56, h=863, fill="scrim"),
        ],
        sizing_h="fill",
        sizing_v="fill",
        cross="min",
    )
    shell, _ = phone_shell("Платформа — Android: боковая панель (light)", [body_content], x=x, y=y)
    return shell


def android_settings_frame(x=0, y=0):
    header = row(
        "Android settings header",
        [text("Title", "Настройки", size=16, weight=600, color="text/primary", fill=True), icon_button("✕", "Закрыть настройки")],
        h=48,
        pad=[0, 12, 0, 12],
        gap=8,
        fill="bg/canvas",
        sizing_h="fill",
    )
    items = [
        frame("Search wrapper", [row("Search field · mobile", [glyph("⌕", size=18, color="icon/faint"), text("Placeholder", "Поиск по настройкам", size=14, color="text/muted", fill=True)], h=40, pad=[0, 10, 0, 10], gap=8, fill="bg/surface", stroke="border/default", radius=8, sizing_h="fill")], pad=[8, 8, 8, 4], sizing_h="fill"),
        frame("Group caption row", [text("Group caption", "Настройки", size=11, weight=600, color="text/tertiary", fill=True)], pad=[4, 8, 2, 8], sizing_h="fill"),
    ]
    for label, icon in SETTINGS_NAV:
        items.append(nav_row(label, icon, False, height=48))
    content = col("Compact settings list", items, gap=2, pad=[8, 0, 8, 8], fill="bg/raised", sizing_h="fill", sizing_v="fill")
    shell, _ = phone_shell("Платформа — Android: настройки (light)", [col("Settings page", [header, hdivider(), content], gap=0, sizing_h="fill", sizing_v="fill")], x=x, y=y)
    return shell


# ---------------------------------------------------------------------------
# Tokens, motion, platform notes
# ---------------------------------------------------------------------------


def swatch(name, desc):
    light, dark_value = COLORS[name]
    value = f"Light {light}  ·  Dark {dark_value}"
    return col(
        f"Swatch · {name}",
        [
            rect("Color", name, w=128, h=26, radius=5, stroke="border/default"),
            text("Token", name, size=11, weight=600, color="text/primary", fill=True),
            text("Usage", desc, size=10.5, color="text/tertiary", fill=True),
            text("Values", value, size=9.5, color="text/muted", fill=True),
        ],
        w=136,
        pad=8,
        gap=4,
        fill="bg/surface",
        stroke="border/subtle",
        radius=8,
    )


def tokens_frame(name, dark=False, x=0, y=0):
    swatches = [swatch(token, desc) for token, desc in TOKEN_VALUES]
    rows = [row("Swatch row", swatches[i : i + 4], gap=10, cross="min") for i in range(0, len(swatches), 4)]
    typography = [
        ("Display · 20 / 600", 20, 600, "text/primary"),
        ("Heading · 16 / 600", 16, 600, "text/primary"),
        ("Block title · 14 / 600", 14, 600, "text/primary"),
        ("Label · 14 / 400", 14, 400, "text/primary"),
        ("Description · 12 / 400", 12, 400, "text/tertiary"),
        ("Caption · 11 / 600", 11, 600, "text/tertiary"),
        ("Error · 12 / 400", 12, 400, "danger"),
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
                "Переменные Milly Theme привязаны к слоям: переключите режим фрейма или поменяйте значение — цвета обновятся везде. Значения синхронизированы с native/assets/styles/tokens.",
                size=12,
                color="text/tertiary",
                fill=True,
            ),
            *rows,
            text("Type section", "Типографика", size=14, weight=600, color="text/primary"),
            col("Typography", typo_rows, gap=4),
            text("Scale section", "Отступы и радиусы", size=14, weight=600, color="text/primary"),
            scale,
        ],
        w=640,
        h=1020,
        x=x,
        y=y,
        pad=24,
        gap=12,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def motion_frame(x=0, y=0):
    profiles = [
        ("Собранный", "×0.75 длительность · ×0.65 сдвиг", "Быстрый отклик для интенсивной работы", 0),
        ("Сбалансированный", "×1.0 длительность · ×1.0 сдвиг", "Ровный и спокойный темп по умолчанию", 1),
        ("Мягкий", "×1.25 длительность · ×1.35 сдвиг", "Чуть медленнее и глубже, для чтения", 2),
    ]
    profile_rows = []
    for label, numbers, desc, active in profiles:
        profile_rows.append(
            row(
                f"Motion profile · {label}",
                [
                    col("Profile text", [text("Profile", label, size=14, weight=500, color="text/primary"), text("Numbers", numbers, size=12, color="text/tertiary"), text("Desc", desc, size=12, color="text/tertiary")], gap=2, sizing_h="fill"),
                    tag("По умолчанию", "accent") if active == 1 else tag("Профиль", "muted"),
                ],
                pad=[10, 0, 10, 0],
                gap=12,
                sizing_h="fill",
            )
        )
    types = [
        ("Отклик", "100–150 мс", "Наведение, нажатие, выбор пункта, переключатель", 72),
        ("Смена контекста", "150–200 мс", "Настройки, вкладки, режимы: fade + сдвиг 6–8 px", 130),
        ("Морфинг", "150 мс", "Подложка сегмента и бегунок переключателя", 96),
        ("Контейнер", "200 мс", "Диалог, панель, выдвижной ящик", 170),
        ("Связность", "450–1200 мс", "Граф, обложки, живые обложки книг", 250),
        ("Покой", "0 мс", "Анимации выключены или reduced motion", 0),
    ]
    type_rows = []
    for i, (name, duration, desc, bar) in enumerate(types):
        if i:
            type_rows.append(hdivider())
        type_rows.append(
            row(
                f"Motion type · {name}",
                [
                    text("Type", name, size=14, weight=500, color="text/primary", width=136),
                    text("Duration", duration, size=12, color="text/tertiary", width=86),
                    text("Where", desc, size=12, color="text/tertiary", fill=True),
                    frame("Travel bar", [rect("Bar", "accent" if bar else "border/strong", w=max(2, bar), h=4, radius=2)], w=110, h=10, layout="horizontal", cross="center") if bar else frame("No travel", [text("Zero", "без сдвига", size=10.5, color="text/muted")], w=110, h=10, layout="horizontal", cross="center"),
                ],
                pad=[10, 0, 10, 0],
                gap=10,
                sizing_h="fill",
            )
        )
    return col(
        "Motion — профили и типы",
        [
            text("Title", "Движение Milly", size=20, weight=600, color="text/primary"),
            text("Subtitle", "Один переключатель «Анимации» и три характера движения. Профиль масштабирует длительность и расстояние всех переходов; при выключенных анимациях всё меняется мгновенно.", size=12, color="text/tertiary", fill=True, line_height=18),
            intro_card("Crisp · Balanced · Soft — выбор в разделе «Интерфейс → Характер движения»; токены длительностей 100–500 мс и кривые ease-out / ease-default остаются общими."),
            block("Профили", profile_rows),
            block("Типы переходов", type_rows),
        ],
        w=760,
        h=900,
        x=x,
        y=y,
        pad=24,
        gap=14,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def platform_notes_frame(x=0, y=0):
    def card(title, badge, lines, tone="accent"):
        return col(
            f"Platform note · {title}",
            [
                row("Title row", [text("Title", title, size=15, weight=600, color="text/primary", fill=True), tag(badge, tone)], gap=8, sizing_h="fill"),
                *[text("Line", line, size=12.5, color="text/tertiary", fill=True, line_height=18) for line in lines],
            ],
            pad=[12, 14, 12, 14],
            gap=8,
            fill="bg/subtle",
            radius=12,
            sizing_h="fill",
        )

    return col(
        "Платформы · отличия оболочки",
        [
            text("Title", "Одна логика Milly — разные оболочки", size=20, weight=600, color="text/primary"),
            text("Subtitle", "Содержимое, токены и компоненты общие. Ниже — то, что реально меняет ui::platform и платформенные настройки окна; превью слева показывают каждый профиль целиком.", size=12.5, color="text/tertiary", fill=True, line_height=18),
            card("Windows", "свои кнопки окна", ["Собственная шапка 40 px; свернуть / развернуть / закрыть справа.", "Кнопка списка окон в шапке; правый отступ 138 px под три кнопки.", "Тень недекорированного окна; ширина шапки 40 px, рейка 40 px."], "accent"),
            card("Linux", "как Windows", ["Визуально совпадает с Windows: та же шапка и свои кнопки окна.", "Платформенные токены не переопределены; Wayland/X11 получают app id «milly».", "Поведенческое отличие: вставка средней кнопкой мыши (primary selection)."], "muted"),
            card("macOS", "системная шапка", ["Слева — системные «светофоры» macOS; приложение рисует ниже только вкладки.", "Своих кнопок окна и правого отступа нет; список окон остаётся в шапке.", "Высота вкладок и рейки — 40 px, как на других desktop-платформах."], "accent"),
            card("Android", "компактная раскладка", ["Оконных кнопок и списка окон нет; приложение работает в безопасных зонах системы.", "Ширина < 600 px: рейка и дерево — выдвижные шторки, шапка 48 px, строки 48 px.", "Контролы и поля — 40 px, шрифт 14 px; настройки открываются списком разделов."], "success"),
            text("Footnote", "NOTE: превью Android показывает светлую тему и типичный размер телефона 412×915; системные часы и индикаторы нарисованы условно.", size=11, color="text/muted", fill=True),
        ],
        w=760,
        h=800,
        x=x,
        y=y,
        pad=24,
        gap=12,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


# ---------------------------------------------------------------------------
# UI kit and ideas
# ---------------------------------------------------------------------------


def primitives_elements_frame(x=0, y=0):
    return col(
        "UI Kit · Элементы",
        [
            text("Title", "Milly UI Kit · элементы", size=20, weight=600, color="text/primary"),
            text("Subtitle", "Базовые контролы Milly: кнопки 36 px, поля и сегменты 32 px, переключатели 36×20, чипы 24 px. Цвета — переменные Milly Theme.", size=12, color="text/tertiary", fill=True, line_height=18),
            text("Section · Buttons", "Кнопки и иконки", size=14, weight=600, color="text/primary"),
            row(
                "Buttons row",
                [
                    button("Создать заметку", "primary"),
                    button("Открыть", "secondary"),
                    button("Подробнее ›", "ghost"),
                    button("Удалить", "danger"),
                    icon_button("⚙", "Настройки"),
                    icon_button("✛", "Добавить"),
                    icon_button("⋯", "Ещё"),
                    icon_button("◧", "Активная", active=True),
                ],
                gap=10,
            ),
            text("Section · Fields", "Поля, сегменты и переключатели", size=14, weight=600, color="text/primary"),
            row(
                "Fields row",
                [
                    field("Поиск по заметкам…", placeholder=True, w=230),
                    dropdown("Светлая", w=150),
                    segmented(["Встроенные", "Сторонние"], 0),
                    segmented(["Собранный", "Сбалансированный", "Мягкий"], 1),
                    switch(True),
                    switch(False),
                    stepper("100"),
                ],
                gap=12,
                wrap=True,
                sizing_h="fill",
            ),
            text("Section · Chips", "Чипы и состояния", size=14, weight=600, color="text/primary"),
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
                        "Обновите каталог плагинов или перезагрузите паки из папки разработчика. Карточка-подсказка стоит над блоками настроек.",
                        [button("Обновить каталог", "secondary"), button("Перезагрузить плагины", "secondary")],
                    ),
                    block(
                        "Пример настроек",
                        [
                            settings_row("Показывать прогресс", "Процент прочитанного в полосе заметки", switch(True)),
                            settings_row("Ширина колонки", "Сколько символов помещается в строке", field("65", w=84, align="center")),
                        ],
                    ),
                ],
                gap=16,
                cross="min",
                sizing_h="fill",
            ),
        ],
        w=1120,
        h=660,
        x=x,
        y=y,
        pad=24,
        gap=12,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def primitives_plugins_frame(x=1160, y=0):
    rows = [
        plugin_toggle_row("Базы", "Показывает файлы .base и блоки баз как таблицы с фильтрами.", "▦", "tile/blue", "tile/blue/ink", settings_button=True, on=True),
        hdivider(),
        plugin_toggle_row("Mermaid", "Рисует блоки Mermaid как диаграммы.", "⁂", "tile/green", "tile/green/ink", on=True),
        hdivider(),
        plugin_toggle_row("Math", "Рендерит блоки формул LaTeX в заметках.", "∑", "tile/teal", "tile/teal/ink", state=("Отключён", "muted"), on=False),
        hdivider(),
        plugin_toggle_row(
            "Сломанный плагин",
            "Плагин установлен, но не смог загрузиться.",
            "!",
            "tile/pink",
            "tile/pink/ink",
            state=("Ошибка", "danger"),
            on=True,
            error="Ошибка загрузки: manifest.toml не найден",
        ),
        hdivider(),
        plugin_install_row("Новый плагин", "Доступен в каталоге, но ещё не установлен.", "◈", "tile/orange", "tile/orange/ink"),
    ]
    return col(
        "UI Kit · Строки плагинов",
        [
            text("Title", "Строки плагинов · состояния", size=20, weight=600, color="text/primary"),
            text("Subtitle", "Плитка 32 px, название и чип состояния, описание. Кнопка «Настройки» есть у плагинов со страницей настроек; у остальных — только переключатель. Строка с ошибкой показывает её под описанием.", size=12, color="text/tertiary", fill=True, line_height=18),
            col("Plugin states card", rows, pad=[0, 12, 0, 12], fill="bg/subtle", radius=12, sizing_h="fill"),
            row(
                "Controls legend",
                [
                    tag("Кнопка «Настройки» → страница плагина", "accent"),
                    tag("Переключатель → включён / отключён", "muted"),
                    tag("Чип → состояние", "outline"),
                ],
                gap=8,
                wrap=True,
                sizing_h="fill",
            ),
        ],
        w=1120,
        h=660,
        x=x,
        y=y,
        pad=24,
        gap=14,
        fill="bg/canvas",
        stroke="border/subtle",
        radius=12,
        clip=True,
    )


def primitives_frame(x=0, y=720):
    return col(
        "UI Kit · Строки настроек",
        [
            text("Title", "Блоки и строки настроек", size=20, weight=600, color="text/primary"),
            text("Subtitle", "Строка = название + человеческое описание + один контрол справа. Блоки — на мягкой карточке bg/subtle с радиусом 12.", size=12, color="text/tertiary", fill=True, line_height=18),
            block(
                "Блок настроек",
                [
                    settings_row("Основное", "Переключатель справа от подписи", switch(True)),
                    settings_row("Характер движения", "Три профиля в сегментированном контроле", segmented(["Собранный", "Сбалансированный", "Мягкий"], 1)),
                    settings_row("Выпадающий список", "Одно значение из списка", dropdown("Автоматически", w=170)),
                    settings_row("Текстовое поле", "Короткое значение или путь", field("milly", w=170)),
                    settings_row("Секретный ключ", "Хранится зашифрованным на этом устройстве", field("••••••••", w=170)),
                    settings_row("Ошибка поля", "Подсказка под строкой красным цветом", field("неверное значение", w=170), error="Значение должно быть числом"),
                ],
            ),
        ],
        w=700,
        h=560,
        x=x,
        y=y,
        pad=24,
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
        pad=24,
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
    add("variable.createCollection", {"name": "Milly Theme", "modes": ["Light", "Dark"]})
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

    # 00 · Tokens + motion
    add_frame(tokens_frame("Tokens — Light", x=0, y=0))
    add_frame(tokens_frame("Tokens — Dark", dark=True, x=680, y=0), dark=True)
    add_frame(motion_frame(x=1360, y=0))

    # 01 · Application
    add("page.add", {"name": "01 · Приложение"})
    add("page.setBackground", {"color": "#eef0f4"})
    add_frame(app_editor_frame("Приложение — Редактор (light)", "windows", x=0, y=0))
    add_frame(app_editor_frame("Приложение — Редактор (dark)", "windows", dark=True, x=1320, y=0), dark=True)

    # 02 · Settings
    add("page.add", {"name": "02 · Настройки"})
    add("page.setBackground", {"color": "#eef0f4"})
    add_frame(settings_shell("Настройки — Интерфейс (light)", "Интерфейс", interface_detail(), x=0, y=0))
    add_frame(settings_shell("Настройки — Плагины: встроенные (light)", "Плагины", plugins_builtin_detail(), x=1160, y=0))
    add_frame(settings_shell("Настройки — Плагины: сторонние (light)", "Плагины", plugins_thirdparty_detail(), x=0, y=1000))
    add_frame(settings_shell("Настройки — Плагины: дополнительно (light)", "Плагины", plugins_advanced_detail(), x=1160, y=1000))
    add_frame(settings_shell("Настройки — Поиск (light)", "Интерфейс", search_detail(), query="шрифт", x=0, y=2000))
    add_frame(settings_shell("Плагин — Kanban (light)", "Плагины", plugin_kanban_detail(), x=1160, y=2000))
    add_frame(settings_shell("Плагин — Kanban (dark)", "Плагины", plugin_kanban_detail(), dark=True, x=0, y=3000), dark=True)
    add_frame(settings_shell("Настройки — Плагины: встроенные (dark)", "Плагины", plugins_builtin_detail(), dark=True, x=1160, y=3000), dark=True)
    add_frame(settings_shell("Плагин — Диктовка (light)", "Плагины", plugin_dictation_detail(), x=0, y=4000))

    # 03 · Platforms
    add("page.add", {"name": "03 · Платформы"})
    add("page.setBackground", {"color": "#eef0f4"})
    add_frame(app_editor_frame("Платформа — Windows (light)", "windows", x=0, y=0))
    add_frame(app_editor_frame("Платформа — Linux (light)", "linux", x=1320, y=0))
    add_frame(app_editor_frame("Платформа — macOS (light)", "macos", x=0, y=840))
    add_frame(platform_notes_frame(x=1320, y=840))
    add_frame(android_editor_frame(x=0, y=1700))
    add_frame(android_drawer_frame(x=452, y=1700))
    add_frame(android_settings_frame(x=904, y=1700))

    # 04 · Primitives
    add("page.add", {"name": "04 · Примитивы"})
    add("page.setBackground", {"color": "#eef0f4"})
    add_frame(primitives_elements_frame(x=0, y=0))
    add_frame(primitives_plugins_frame(x=1160, y=0))
    add_frame(primitives_frame(x=0, y=700))

    # 05 · Ideas
    add("page.add", {"name": "05 · Идеи"})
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
    script.write_text(json.dumps(commands, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")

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
        modes_script.write_text(json.dumps(mode_commands, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
        run_cli(["run", str(modes_script), "--in", str(OUT), "--out", str(OUT), "--in-place"])

    info = run_cli(["info", str(OUT)])
    print(info.stdout.strip())

    if no_preview:
        return
    PREVIEWS.mkdir(parents=True, exist_ok=True)
    preview_frames = [
        ("Tokens — Light", "tokens-light.png"),
        ("Tokens — Dark", "tokens-dark.png"),
        ("Motion — профили и типы", "motion.png"),
        ("Приложение — Редактор (light)", "app-editor-light.png"),
        ("Приложение — Редактор (dark)", "app-editor-dark.png"),
        ("Настройки — Интерфейс (light)", "settings-interface-light.png"),
        ("Настройки — Плагины: встроенные (light)", "settings-plugins-builtin-light.png"),
        ("Настройки — Плагины: встроенные (dark)", "settings-plugins-builtin-dark.png"),
        ("Настройки — Плагины: сторонние (light)", "settings-plugins-thirdparty-light.png"),
        ("Настройки — Плагины: дополнительно (light)", "settings-plugins-advanced-light.png"),
        ("Настройки — Поиск (light)", "settings-search-light.png"),
        ("Плагин — Kanban (light)", "plugin-kanban-light.png"),
        ("Плагин — Kanban (dark)", "plugin-kanban-dark.png"),
        ("Плагин — Диктовка (light)", "plugin-dictation-light.png"),
        ("Платформа — Windows (light)", "platform-windows-light.png"),
        ("Платформа — Linux (light)", "platform-linux-light.png"),
        ("Платформа — macOS (light)", "platform-macos-light.png"),
        ("Платформа — Android (light)", "platform-android-light.png"),
        ("Платформа — Android: боковая панель (light)", "platform-android-drawer-light.png"),
        ("Платформа — Android: настройки (light)", "platform-android-settings-light.png"),
        ("Платформы · отличия оболочки", "platform-notes.png"),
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

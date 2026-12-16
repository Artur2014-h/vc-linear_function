"""Линейная функция y = kx + b: вычисления и график.

Запуск: python linear_function.py

• формула показывается сверху, а k и b задаются полями рядом с x и y;
• по x находит y, по y находит x, по x и y находит k;
• всегда рисует график прямой и отмечает найденную точку.
"""

from __future__ import annotations

import math
import re
import tkinter as tk

BG = "#f4f6fb"
PANEL = "#ffffff"
TEXT = "#111827"
MUTED = "#6b7280"
ACCENT = "#2563eb"
ACCENT_DARK = "#1d4ed8"
ACCENT_SOFT = "#eff6ff"
ACCENT_BORDER = "#dbeafe"
ERROR = "#b91c1c"
ERROR_SOFT = "#fef2f2"
ERROR_BORDER = "#fecaca"
GRID = "#e5e7eb"
AXIS = "#4b5563"
POINT_COLOR = "#dc2626"
GUIDE = "#f59e0b"

_CYR = str.maketrans({"х": "x", "у": "y", "к": "k", "Х": "x", "У": "y", "К": "k", "−": "-"})
_NUM_PREFIX = re.compile(r"^-?\d{0,9}([.,]\d{0,6})?$")


class FormulaError(ValueError):
    pass


# ---------------------------------------------------------------- числа


def fmt_num(value: float) -> str:
    if abs(value) < 5e-10:
        value = 0.0
    if abs(value) < 1e15 and abs(value - round(value)) < 1e-9:
        return str(int(round(value)))
    return f"{value:.10g}"


def _coef_text(k: float) -> str:
    if abs(k - 1.0) < 1e-9:
        return "x"
    if abs(k + 1.0) < 1e-9:
        return "-x"
    return f"{fmt_num(k)}x"


def formula_text(k: float, b: float) -> str:
    if abs(k) < 5e-10:
        return f"y = {fmt_num(b)}"
    text = f"y = {_coef_text(k)}"
    if abs(b) >= 5e-10:
        text += (" + " if b > 0 else " - ") + fmt_num(abs(b))
    return text


def _nice_step(span: float, target: int) -> float:
    raw = span / max(1, target)
    mag = 10 ** math.floor(math.log10(raw))
    for m in (1, 2, 5, 10):
        if raw <= m * mag * (1 + 1e-9):
            return m * mag
    return 10 * mag


def _ticks(lo: float, hi: float, step: float) -> list[float]:
    first = math.ceil(lo / step - 1e-9) * step
    out = []
    v = first
    while v <= hi + step * 1e-9:
        out.append(round(v, 12))
        v += step
    return out


def _fmt_tick(value: float) -> str:
    value = round(value, 10)
    if abs(value) < 1e-12:
        return "0"
    return f"{value:g}"


# ---------------------------------------------------------------- график


class GraphView(tk.Canvas):
    def __init__(self, master):
        super().__init__(master, bg="#ffffff", highlightthickness=1, highlightbackground=GRID)
        self.k: float | None = None
        self.b: float = 0.0
        self.point: tuple[float, float] | None = None
        self.note: str = ""
        self.bind("<Configure>", lambda _e: self.redraw())

    def show(self, k, b, point, note=""):
        self.k = k
        self.b = 0.0 if b is None else b
        self.point = point
        self.note = note
        self.redraw()

    def redraw(self):
        self.delete("all")
        w, h = self.winfo_width(), self.winfo_height()
        if w < 80 or h < 80:
            return
        left, right, top, bottom = 64, 30, 30, 50
        plot_w, plot_h = w - left - right, h - top - bottom
        if plot_w < 40 or plot_h < 40:
            return

        k, b, point = self.k, self.b, self.point
        xs = [-10.0, 10.0]
        ys = [k * v + b for v in xs] if k is not None else [-10.0, 10.0]
        if point is not None:
            xs += [point[0] - 4.0, point[0] + 4.0]
            ys += [point[1] - 4.0, point[1] + 4.0]

        xmin, xmax = min(xs), max(xs)
        ymin, ymax = min(ys), max(ys)
        pad_x = (xmax - xmin) * 0.08 or 1.0
        pad_y = (ymax - ymin) * 0.08 or 1.0
        xmin, xmax = xmin - pad_x, xmax + pad_x
        ymin, ymax = ymin - pad_y, ymax + pad_y

        scale = min(plot_w / (xmax - xmin), plot_h / (ymax - ymin))
        xc, yc = (xmin + xmax) / 2.0, (ymin + ymax) / 2.0
        xmin, xmax = xc - plot_w / scale / 2.0, xc + plot_w / scale / 2.0
        ymin, ymax = yc - plot_h / scale / 2.0, yc + plot_h / scale / 2.0

        def sx(x: float) -> float:
            return left + (x - xmin) * scale

        def sy(y: float) -> float:
            return top + (ymax - y) * scale

        step_x = _nice_step(xmax - xmin, max(3, plot_w // 90))
        step_y = _nice_step(ymax - ymin, max(3, plot_h // 60))
        ticks_x = _ticks(xmin, xmax, step_x)
        ticks_y = _ticks(ymin, ymax, step_y)

        for t in ticks_x:
            x = sx(t)
            self.create_line(x, top, x, top + plot_h, fill=GRID)
        for t in ticks_y:
            y = sy(t)
            self.create_line(left, y, left + plot_w, y, fill=GRID)

        axis_y = sy(0.0) if ymin <= 0.0 <= ymax else top + plot_h
        axis_x = sx(0.0) if xmin <= 0.0 <= xmax else left

        self.create_line(left, axis_y, left + plot_w + 10, axis_y, fill=AXIS,
                         width=1.5, arrow="last", arrowshape=(10, 12, 4))
        self.create_line(axis_x, top + plot_h, axis_x, top - 10, fill=AXIS,
                         width=1.5, arrow="last", arrowshape=(10, 12, 4))
        self.create_text(left + plot_w - 6, axis_y - 14, text="x", fill=AXIS,
                         font=("Segoe UI", 11))
        self.create_text(axis_x + 10, top + 4, text="y", fill=AXIS,
                         font=("Segoe UI", 11), anchor="nw")

        for t in ticks_x:
            self.create_text(sx(t), top + plot_h + 8, text=_fmt_tick(t), fill=MUTED,
                             font=("Segoe UI", 9), anchor="n")
        for t in ticks_y:
            self.create_text(left - 8, sy(t), text=_fmt_tick(t), fill=MUTED,
                             font=("Segoe UI", 9), anchor="e")

        if k is not None:
            self.create_line(sx(xmin), sy(k * xmin + b), sx(xmax), sy(k * xmax + b),
                             fill=ACCENT, width=2.5, capstyle="round")

        if point is not None:
            px, py = sx(point[0]), sy(point[1])
            if left - 40 <= px <= left + plot_w + 40 and top - 40 <= py <= top + plot_h + 40:
                self.create_line(px, py, px, axis_y, fill=GUIDE, dash=(4, 4))
                self.create_line(px, py, axis_x, py, fill=GUIDE, dash=(4, 4))
                self.create_oval(px - 5, py - 5, px + 5, py + 5, fill=POINT_COLOR,
                                 outline="#ffffff", width=2)
                item = self.create_text(
                    px + 10, py - 10, text=f"({fmt_num(point[0])}; {fmt_num(point[1])})",
                    anchor="sw", fill=POINT_COLOR, font=("Segoe UI", 10))
                self._add_text_bg(item, "#fff1f2", "#fecdd3")

        if k is not None:
            item = self.create_text(left + 8, top + 6, text=formula_text(k, b),
                                    anchor="nw", fill=TEXT, font=("Segoe UI", 13))
            self._add_text_bg(item, ACCENT_SOFT, ACCENT_BORDER)

        if self.note:
            lines = self.note.split("\n")
            cy = top + plot_h / 2 - (len(lines) - 1) * 9
            for i, line in enumerate(lines):
                self.create_text(left + plot_w / 2, cy + i * 18, text=line,
                                 fill="#9ca3af", font=("Segoe UI", 12), justify="center")

    def _add_text_bg(self, item: int, fill: str, outline: str) -> None:
        bbox = self.bbox(item)
        if bbox is None:
            return
        x1, y1, x2, y2 = bbox
        rect = self.create_rectangle(x1 - 6, y1 - 4, x2 + 6, y2 + 4,
                                     fill=fill, outline=outline)
        self.tag_lower(rect, item)


# ---------------------------------------------------------------- окно


class App(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title("Линейная функция y = kx + b")
        self.configure(bg=BG)
        self.minsize(980, 720)
        self._set_icon()

        self.formula_k: float | None = None
        self.formula_b: float | None = None
        self.k_solved: float | None = None
        self.point: tuple[float, float] | None = None
        self._parse_job: str | None = None

        self.fk_var = tk.StringVar(value="2")
        self.fb_var = tk.StringVar(value="3")
        self.x_var = tk.StringVar()
        self.y_var = tk.StringVar()

        self._build_ui()
        for var in (self.fk_var, self.fb_var):
            var.trace_add("write", self._on_formula_edit)

        w, h = 1140, 740
        x = max(0, (self.winfo_screenwidth() - w) // 2)
        y = max(0, (self.winfo_screenheight() - h) // 3)
        self.geometry(f"{w}x{h}+{x}+{y}")

        self._apply_formula_now()

    # ------------------------------------------------------------ интерфейс

    def _set_icon(self):
        icon = tk.PhotoImage(width=32, height=32)
        icon.put("#ffffff", to=(0, 0, 32, 32))
        icon.put("#9ca3af", to=(4, 15, 28, 16))
        icon.put("#9ca3af", to=(15, 4, 16, 28))
        for i in range(20):
            icon.put(ACCENT, to=(6 + i, 26 - i, 8 + i, 28 - i))
        self.iconphoto(True, icon)
        self._icon = icon

    def _build_ui(self):
        root = tk.Frame(self, bg=BG)
        root.pack(fill="both", expand=True)
        root.columnconfigure(0, minsize=390)
        root.columnconfigure(1, weight=1)
        root.rowconfigure(0, weight=1)

        panel = tk.Frame(root, bg=PANEL, width=390)
        panel.grid(row=0, column=0, sticky="nsew")
        panel.pack_propagate(False)

        inner = tk.Frame(panel, bg=PANEL)
        inner.pack(fill="both", expand=True, padx=24, pady=20)

        tk.Label(inner, text="Линейная функция", bg=PANEL, fg=TEXT,
                 font=("Segoe UI", 20, "bold"), anchor="w").pack(fill="x")
        tk.Label(inner, text="y = kx + b  •  вычисления и график", bg=PANEL,
                 fg=MUTED, font=("Segoe UI", 10), anchor="w").pack(fill="x", pady=(1, 14))

        self._section(inner, "ФОРМУЛА")

        self.formula_card = tk.Frame(inner, bg=ACCENT_SOFT, highlightthickness=1,
                                     highlightbackground=ACCENT_BORDER)
        self.formula_card.pack(fill="x")
        self.formula_label = tk.Label(self.formula_card, text="y = kx + b",
                                      bg=ACCENT_SOFT, fg="#1e3a8a",
                                      font=("Consolas", 19, "bold"), padx=12, pady=10)
        self.formula_label.pack(fill="x")

        tk.Label(inner,
                 text="Формула только показывается.\n"
                      "k и b меняются в полях ниже.",
                 bg=PANEL, fg=MUTED, font=("Segoe UI", 9), justify="left",
                 anchor="w", wraplength=320).pack(fill="x", pady=(8, 0))

        tk.Frame(inner, bg="#eef0f4", height=1).pack(fill="x", pady=12)

        self._section(inner, "ПАРАМЕТРЫ")
        values = tk.Frame(inner, bg=PANEL)
        values.pack(fill="x")
        values.columnconfigure(1, weight=0, minsize=230)

        self._v_k = (self.register(self._valid_k), "%P")
        self._v_b = (self.register(self._valid_b), "%P")

        tk.Label(values, text="k =", bg=PANEL, fg=TEXT,
                 font=("Segoe UI", 13, "bold")).grid(row=0, column=0, sticky="w", pady=2)
        self.k_entry = self._entry(values, self.fk_var)
        self.k_entry.configure(validate="key", validatecommand=self._v_k)
        self.k_entry.grid(row=0, column=1, sticky="w", padx=(12, 0), pady=2, ipady=5)
        self.k_entry.bind("<Return>", lambda _e: self._apply_formula_now())

        tk.Label(values, text="b =", bg=PANEL, fg=TEXT,
                 font=("Segoe UI", 13, "bold")).grid(row=1, column=0, sticky="w", pady=2)
        self.b_entry = self._entry(values, self.fb_var)
        self.b_entry.configure(validate="key", validatecommand=self._v_b)
        self.b_entry.grid(row=1, column=1, sticky="w", padx=(12, 0), pady=2, ipady=5)
        self.b_entry.bind("<Return>", lambda _e: self._apply_formula_now())

        tk.Label(values, text="x =", bg=PANEL, fg=TEXT,
                 font=("Segoe UI", 13, "bold")).grid(row=2, column=0, sticky="w", pady=(10, 2))
        self.x_entry = self._entry(values, self.x_var)
        self.x_entry.grid(row=2, column=1, sticky="w", padx=(12, 0), pady=(10, 2), ipady=5)
        self.x_entry.bind("<Return>", lambda _e: self._find_y())

        tk.Label(values, text="y =", bg=PANEL, fg=TEXT,
                 font=("Segoe UI", 13, "bold")).grid(row=3, column=0, sticky="w", pady=2)
        self.y_entry = self._entry(values, self.y_var)
        self.y_entry.grid(row=3, column=1, sticky="w", padx=(12, 0), pady=2, ipady=5)
        self.y_entry.bind("<Return>", lambda _e: self._find_x())

        tk.Label(inner,
                 text="k — число или буква k · b — любое число\n"
                      "пустое b считается нулём",
                 bg=PANEL, fg=MUTED, font=("Segoe UI", 9), justify="left",
                 anchor="w", wraplength=320).pack(fill="x", pady=(8, 0))

        buttons = tk.Frame(inner, bg=PANEL)
        buttons.pack(fill="x", pady=(14, 0))
        self._button(buttons, "Найти y  по x", self._find_y, primary=True).pack(fill="x")
        self._button(buttons, "Найти x  по y", self._find_x, primary=True).pack(
            fill="x", pady=(6, 0))
        self._button(buttons, "Найти k  по x и y", self._find_k, primary=True).pack(
            fill="x", pady=(6, 0))

        self.result_card = tk.Frame(inner, bg=ACCENT_SOFT, highlightthickness=1,
                                    highlightbackground=ACCENT_BORDER)
        self.result_card.pack(fill="x", pady=(14, 0))
        self.result_label = tk.Label(self.result_card, text="", bg=ACCENT_SOFT, fg=TEXT,
                                     font=("Segoe UI", 12), justify="left", anchor="w",
                                     wraplength=300)
        self.result_label.pack(fill="x", padx=12, pady=10)

        graph_holder = tk.Frame(root, bg=BG)
        graph_holder.grid(row=0, column=1, sticky="nsew")
        self.graph = GraphView(graph_holder)
        self.graph.pack(fill="both", expand=True, padx=18, pady=18)

    @staticmethod
    def _section(parent, text):
        tk.Label(parent, text=text, bg=PANEL, fg=MUTED,
                 font=("Segoe UI", 9, "bold"), anchor="w").pack(fill="x", pady=(0, 4))

    @staticmethod
    def _entry(parent, var, font=("Segoe UI", 15)):
        return tk.Entry(parent, textvariable=var, width=28, font=font, bg="#f9fafb", fg=TEXT,
                        insertbackground=TEXT, relief="flat", highlightthickness=1,
                        highlightbackground="#d1d5db", highlightcolor=ACCENT)

    @staticmethod
    def _chip(parent, var, width, validate):
        return tk.Entry(parent, textvariable=var, width=width, justify="center",
                        font=("Consolas", 15), bg="#f9fafb", fg=TEXT,
                        insertbackground=TEXT, relief="flat", highlightthickness=1,
                        highlightbackground="#d1d5db", highlightcolor=ACCENT,
                        validate="key", validatecommand=validate)

    @staticmethod
    def _button(parent, text, command, primary=False):
        bg = ACCENT if primary else "#f3f4f6"
        hover = ACCENT_DARK if primary else "#e5e7eb"
        fg = "#ffffff" if primary else TEXT
        btn = tk.Button(parent, text=text, command=command, bg=bg, fg=fg,
                        activebackground=hover, activeforeground=fg, relief="flat", bd=0,
                        cursor="hand2", font=("Segoe UI", 12, "bold" if primary else "normal"),
                        padx=14, pady=11)
        btn.bind("<Enter>", lambda _e: btn.configure(bg=hover))
        btn.bind("<Leave>", lambda _e: btn.configure(bg=bg))
        return btn

    # ------------------------------------------------------------ проверка полей

    @staticmethod
    def _valid_k(proposed):
        value = proposed.strip().lower().translate(_CYR)
        if value == "":
            return True
        if value == "k":
            return len(proposed.strip()) == 1
        return bool(_NUM_PREFIX.fullmatch(value))

    @staticmethod
    def _valid_b(proposed):
        value = proposed.strip().translate(_CYR)
        return value == "" or bool(_NUM_PREFIX.fullmatch(value))

    @staticmethod
    def _field_number(text: str, name: str) -> float:
        try:
            value = float(text.replace(",", "."))
        except ValueError:
            raise FormulaError(f"В поле {name} должно быть число.") from None
        if not math.isfinite(value):
            raise FormulaError(f"В поле {name} должно быть конечное число.")
        return value

    def _read_formula(self) -> tuple[float | None, float]:
        k_text = self.fk_var.get().strip().lower().translate(_CYR)
        if k_text == "":
            raise FormulaError("Введите k — число или букву k.")
        if k_text == "k":
            k = None
        else:
            k = self._field_number(k_text, "k")

        b_text = self.fb_var.get().strip().translate(_CYR)
        if b_text in ("", "+", "-"):
            b = 0.0
        else:
            b = self._field_number(b_text, "b")

        return k, b

    # ------------------------------------------------------------ формула

    def _on_formula_edit(self, *_args):
        if self._parse_job is not None:
            self.after_cancel(self._parse_job)
        self._parse_job = self.after(350, self._apply_formula_now)

    def _apply_formula_now(self):
        if self._parse_job is not None:
            self.after_cancel(self._parse_job)
            self._parse_job = None
        try:
            k, b = self._read_formula()
        except FormulaError as exc:
            self.formula_k = None
            self.formula_b = None
            self.k_solved = None
            self.point = None
            self._set_result(str(exc), "error")
            self._refresh_graph()
            return

        changed = self.formula_b is None or (k, b) != (self.formula_k, self.formula_b)
        self.formula_k, self.formula_b = k, b
        if changed:
            self.k_solved = None
            self.point = None
        self._refresh_graph()
        if k is not None:
            self._set_result(
                f"Функция: {formula_text(k, b)}\nВведите x, y или оба значения.", "info")
        else:
            self._set_result("k пока неизвестен.\nВведите x и y и нажмите «Найти k».", "muted")

    def _ensure_formula(self) -> tuple[float | None, float] | None:
        if self._parse_job is not None:
            self.after_cancel(self._parse_job)
            self._parse_job = None
        try:
            k, b = self._read_formula()
        except FormulaError as exc:
            self._set_result(str(exc), "error")
            return None
        if self.formula_b is None or (k, b) != (self.formula_k, self.formula_b):
            self.formula_k, self.formula_b = k, b
            self.k_solved = None
            self.point = None
            self._refresh_graph()
        return k, b

    # ------------------------------------------------------------ действия

    def _read_number(self, var: tk.StringVar, name: str) -> float | None:
        raw = var.get().strip()
        if not raw:
            self._set_result(f"Введите значение {name}.", "error")
            return None
        try:
            value = float(raw.translate(_CYR).replace(",", "."))
        except ValueError:
            self._set_result(f"«{raw}» — это не число.\nВведите число для {name}.", "error")
            return None
        if not math.isfinite(value):
            self._set_result(f"Значение {name} должно быть конечным числом.", "error")
            return None
        return value

    def _find_y(self):
        data = self._ensure_formula()
        if data is None:
            return
        formula_k, b = data
        k = formula_k if formula_k is not None else self.k_solved
        if k is None:
            self._set_result("Сначала найдите k: введите x и y и нажмите «Найти k».", "error")
            return
        x = self._read_number(self.x_var, "x")
        if x is None:
            return
        y = k * x + b
        self.point = (x, y)
        self._refresh_graph()
        self._set_result(f"x = {fmt_num(x)}\ny = {fmt_num(y)}", "info")

    def _find_x(self):
        data = self._ensure_formula()
        if data is None:
            return
        formula_k, b = data
        k = formula_k if formula_k is not None else self.k_solved
        if k is None:
            self._set_result("Сначала найдите k: введите x и y и нажмите «Найти k».", "error")
            return
        y = self._read_number(self.y_var, "y")
        if y is None:
            return
        if abs(k) < 1e-12:
            if abs(y - b) < 1e-9:
                self._set_result(
                    f"При k = 0 прямая горизонтальна: y = {fmt_num(b)}.\n"
                    "Подходит любое x.", "muted")
            else:
                self._set_result(
                    f"При k = 0 значение y всегда равно {fmt_num(b)}.\n"
                    "Такого x не существует.", "muted")
            return
        x = (y - b) / k
        self.point = (x, y)
        self._refresh_graph()
        self._set_result(f"y = {fmt_num(y)}\nx = {fmt_num(x)}", "info")

    def _find_k(self):
        data = self._ensure_formula()
        if data is None:
            return
        formula_k, b = data
        x = self._read_number(self.x_var, "x")
        if x is None:
            return
        y = self._read_number(self.y_var, "y")
        if y is None:
            return

        if abs(x) < 1e-12:
            if formula_k is None:
                raise_text = "При x = 0 коэффициент k не влияет на y.\nПопробуйте другой x."
            else:
                raise_text = (f"k = {fmt_num(formula_k)} (из формулы).\n"
                              "При x = 0 по точке k не определить.")
            self._set_result(raise_text, "error" if formula_k is None else "info")
            return

        k_found = (y - b) / x
        self.point = (x, y)
        if formula_k is None:
            self.k_solved = k_found
            self._refresh_graph()
            self._set_result(
                f"k = {fmt_num(k_found)}\nПрямая: {formula_text(k_found, b)}", "info")
        else:
            self._refresh_graph()
            if abs(formula_k * x + b - y) < 1e-9:
                self._set_result(
                    f"k = {fmt_num(k_found)}\n"
                    f"Точка лежит на прямой {formula_text(formula_k, b)}.", "info")
            else:
                self._set_result(
                    f"k = {fmt_num(k_found)}\n"
                    f"По формуле k = {fmt_num(formula_k)}; точка не лежит на прямой.", "info")

    # ------------------------------------------------------------ вывод

    def _refresh_graph(self):
        if self.formula_b is None:
            self.formula_label.configure(text="y = kx + b")
            self.graph.show(None, None, None, "Проверьте параметры —\nздесь появится график")
            return
        if self.formula_k is not None:
            self.formula_label.configure(text=formula_text(self.formula_k, self.formula_b))
            self.graph.show(self.formula_k, self.formula_b, self.point)
        elif self.k_solved is not None:
            self.formula_label.configure(text=formula_text(self.k_solved, self.formula_b))
            self.graph.show(self.k_solved, self.formula_b, self.point)
        else:
            b = self.formula_b
            if abs(b) < 5e-10:
                template = "y = kx"
            else:
                template = f"y = kx {'+ ' if b > 0 else '- '}{fmt_num(abs(b))}"
            self.formula_label.configure(text=template)
            self.graph.show(None, None, None, "k неизвестен.\nВведите x и y и нажмите «Найти k»")

    def _set_result(self, text: str, kind: str = "info") -> None:
        palette = {
            "info": (ACCENT_SOFT, ACCENT_BORDER, "#1e3a8a"),
            "error": (ERROR_SOFT, ERROR_BORDER, ERROR),
            "muted": ("#f9fafb", GRID, MUTED),
        }
        bg, border, fg = palette.get(kind, palette["info"])
        self.result_card.configure(bg=bg, highlightbackground=border)
        self.result_label.configure(text=text, bg=bg, fg=fg)


def _enable_dpi_awareness():
    try:
        import ctypes
        ctypes.windll.shcore.SetProcessDpiAwareness(1)
    except Exception:
        pass


def main():
    _enable_dpi_awareness()
    App().mainloop()


if __name__ == "__main__":
    main()

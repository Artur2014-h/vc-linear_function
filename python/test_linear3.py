import os
import sys
import tkinter as tk

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import linear_function as lf

fails = []

def check(name, cond):
    print(("[OK] " if cond else "[FAIL] ") + name)
    if not cond:
        fails.append(name)

app = lf.App()
app.withdraw()
app.update()

try:
    check("стартовая формула", app.formula_k == 2 and app.formula_b == 3)
    check("лейбл формулы", app.formula_label.cget("text") == "y = 2x + 3")

    app.x_var.set("4")
    app._find_y()
    app.update()
    check("y по x", "y = 11" in app.result_label.cget("text"))
    check("точка", app.point == (4.0, 11.0))

    app.y_var.set("11")
    app.x_var.set("")
    app._find_x()
    app.update()
    check("x по y", "x = 4" in app.result_label.cget("text"))

    # изменить b в поле параметров
    app.fb_var.set("-3")
    app._apply_formula_now()
    app.update()
    check("b отрицательный из поля", app.formula_b == -3)
    check("лейбл обновился", app.formula_label.cget("text") == "y = 2x - 3")

    app.x_var.set("4")
    app.y_var.set("")
    app._find_y()
    app.update()
    check("y при b=-3", "y = 5" in app.result_label.cget("text"))

    # неизвестный k
    app.fk_var.set("k")
    app.fb_var.set("3")
    app._apply_formula_now()
    app.update()
    check("k неизвестен", app.formula_k is None and app.formula_b == 3)
    check("лейбл k неизвестен", app.formula_label.cget("text") == "y = kx + 3")

    app.x_var.set("4")
    app.y_var.set("11")
    app._find_k()
    app.update()
    check("k найден", app.k_solved == 2)
    check("лейбл после k", app.formula_label.cget("text") == "y = 2x + 3")

    # пустой b
    app.fk_var.set("2")
    app.fb_var.set("")
    app._apply_formula_now()
    app.update()
    check("пустой b = 0", app.formula_b == 0.0)
    check("лейбл b=0", app.formula_label.cget("text") == "y = 2x")

    # верхняя формула не редактируемая (это Label, не Entry)
    check("формула - Label", isinstance(app.formula_label, tk.Label))

    # есть поля k,b,x,y
    check("есть k_entry", isinstance(app.k_entry, tk.Entry))
    check("есть b_entry", isinstance(app.b_entry, tk.Entry))
    check("есть x_entry", isinstance(app.x_entry, tk.Entry))
    check("есть y_entry", isinstance(app.y_entry, tk.Entry))

    # кнопки синие
    def all_widgets(widget):
        for child in widget.winfo_children():
            yield child
            yield from all_widgets(child)
    buttons = [w for w in all_widgets(app) if isinstance(w, tk.Button)]
    check("три кнопки", len(buttons) == 3)
    check("кнопки синие", all(str(b.cget("bg")) == lf.ACCENT for b in buttons))

finally:
    app.destroy()

print()
if fails:
    print("FAILED:", fails)
    sys.exit(1)
print("ALL TESTS PASSED")

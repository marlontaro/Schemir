# -*- coding: utf-8 -*-
"""Arma las paginas con las que se sacan las capturas del README.

Por que esto existe: las capturas del README se quedaron viejas hasta el punto
de ensenar el nombre ANTERIOR del proyecto, y nadie se dio cuenta porque
rehacerlas era un trabajo manual que no estaba escrito en ninguna parte. Esto
lo deja escrito.

Lo que se ve en las capturas es la aplicacion de verdad: el mismo index.html,
el mismo CSS y el mismo main.js. Lo unico que se sustituye es el puente a Rust,
y no para inventarse las respuestas:

- El catalogo de tipos del motor (`dialect_info`) viene de `dialectos.json`,
  volcado de lo que devuelve el Rust.
- La comparacion viene de correr el comparador DE VERDAD sobre dos SQLite de
  verdad, con `cargo run --example captura_comparacion`. El JSON que sale es el
  que la pantalla recibiria.

La alternativa era dibujar las pantallas a mano, que es justo lo que una
captura no debe ser.

Como se usa, de principio a fin:

    python scripts/capturas.py bases          # crea las dos bases de prueba
    cd src-tauri && cargo run --quiet --example captura_comparacion -- \
        ../target/capturas/a.db ../target/capturas/b.db \
        > ../target/capturas/comparacion.json
    python scripts/capturas.py disenador      # genera src/_captura*.html
    python scripts/capturas.py comparacion
    python scripts/capturas.py diagrama
    cd src && python -m http.server 8777      # las paginas piden main.js

y luego, por cada una, con Chrome sin ventana:

    chrome --headless=new --disable-gpu --hide-scrollbars \
           --force-device-scale-factor=2 --window-size=1500,880 \
           --run-all-compositor-stages-before-draw --virtual-time-budget=30000 \
           --screenshot=docs/img/comparacion.png \
           http://localhost:8777/_captura_comparacion.html

Los dos modificadores raros hacen falta: sin `--run-all-compositor-stages-
before-draw` la foto sale a mitad de una animacion y la pantalla aparece
descolorida, y sin un `--virtual-time-budget` largo sale antes de que el guion
termine de preparar la vista. Las paginas `_captura*.html` ademas apagan toda
transicion y animacion por lo mismo.
"""
import io, json, os, sys, time

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BASE = os.path.join(RAIZ, "src") + os.sep
AQUI = os.path.dirname(os.path.abspath(__file__)) + os.sep
# Carpeta de trabajo: las dos bases de prueba y el JSON de la comparacion.
SP = os.environ.get("SCHEMIR_CAPTURAS", os.path.join(RAIZ, "target", "capturas")) + os.sep

with io.open(AQUI + "dialectos.json", encoding="utf-8") as f:
    DIALECTOS = json.load(f)

STUB = """
<style>
/* Sin transiciones ni animaciones: el navegador sin ventana dispara la foto
   cuando le toca, y con una animacion a medias sale la pantalla descolorida.
   Esto es solo de la pagina de captura; la aplicacion no se toca. */
*, *::before, *::after {
  transition: none !important;
  animation: none !important;
}
</style>
<script>
window.__TAURI__ = {
  dialog: { ask: async () => true, confirm: async () => true },
  core: {
    invoke: async (cmd, args) => {
      if (cmd === "dialect_info") {
        const d = (args && (args.dialect || args.Dialect)) || "sqlserver";
        const t = __DIALECTOS__;
        return t[d] || t.sqlserver;
      }
      // La comparacion DE VERDAD: este JSON lo escupio el codigo Rust del
      // programa leyendo dos SQLite reales (examples/captura_comparacion.rs).
      // Aqui solo se le ahorra el puente, no se inventa la respuesta.
      if (cmd === "compare_databases") return __COMPARACION__;
      if (cmd === "test_connection") return "SQLite";
      throw new Error("sin backend: " + cmd);
    },
  },
};
try { localStorage.clear(); } catch (e) {}
</script>
"""

GUION = """
<script>
// Deja la pantalla lista para la foto y avisa poniendo un atributo en <html>.
(function () {
  function listo() {
    try { return typeof DZ_EJEMPLOS !== "undefined" && document.querySelector("#mode-design"); }
    catch (e) { return false; }
  }
  function clic(sel) { const e = document.querySelector(sel); if (e) e.click(); }
  function esperar(ms) { return new Promise((r) => setTimeout(r, ms)); }
  async function preparar() {
    for (let i = 0; i < 200 && !listo(); i++) await esperar(50);
    if (!listo()) { document.documentElement.setAttribute("data-captura", "fallo"); return; }
    __PASOS__
    document.documentElement.setAttribute("data-captura", "listo");
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", preparar);
  else preparar();
})();
</script>
"""


def generar(nombre, pasos, comparacion="null"):
    with io.open(BASE + "index.html", encoding="utf-8") as f:
        html = f.read()
    if html.count('<script src="main.js"></script>') != 1:
        sys.exit("no encuentro el script de main.js")
    v = str(int(time.time()))
    stub = STUB.replace("__DIALECTOS__", json.dumps(DIALECTOS)).replace("__COMPARACION__", comparacion)
    guion = GUION.replace("__PASOS__", pasos)
    html = html.replace(
        '<script src="main.js"></script>',
        stub + '<script src="main.js?v=%s"></script>' % v + guion,
    )
    html = html.replace('href="styles.css"', 'href="styles.css?v=%s"' % v)
    with open(BASE + nombre, "wb") as f:
        f.write(html.encode("utf-8"))
    print(nombre, "listo, v=" + v)
    return v


PASOS_DISENADOR = """
    // Ingles y tema oscuro, como el resto de capturas del README.
    clic('.lang-toggle button[data-lang="en"]');
    await esperar(150);
    const bOsc = [...document.querySelectorAll("button")].find((b) => (b.title || "") === "Dark");
    if (bOsc) bOsc.click();
    await esperar(150);
    clic("#mode-design");
    await esperar(300);
    await applyDialect("sqlserver");
    const ej = DZ_EJEMPLOS.find((e) => (e.id || e.nombre) === "ventas") || DZ_EJEMPLOS[0];
    cargarEjemplo(ej);
    await esperar(500);
    // Sin acomodar: la disposicion propia del ejemplo se reparte a lo ancho,
    // que es como se ve el modelo entero de una vez.
    try { dzZoomAjustar(); } catch (e) {}
    await esperar(600);
"""


COMUN_TEMA = """
    clic('.lang-toggle button[data-lang="en"]');
    await esperar(150);
    const bOsc = [...document.querySelectorAll("button")].find((b) => (b.title || "") === "Dark");
    if (bOsc) bOsc.click();
    await esperar(150);
"""

PASOS_COMPARACION = COMUN_TEMA + """
    // Las dos tarjetas en SQLite, con los archivos de verdad.
    for (const [lado, ruta] of [["a", "__A__"], ["b", "__B__"]]) {
      const card = document.querySelector('[data-side="' + lado + '"]')
                || document.querySelectorAll(".conn-card, article")[lado === "a" ? 0 : 1];
      const bt = [...card.querySelectorAll("button")].find((b) => b.textContent.trim() === "SQLite");
      if (bt) bt.click();
      await esperar(120);
      const inp = card.querySelector('input[name="path"]');
      if (inp) { inp.value = ruta; inp.dispatchEvent(new Event("input", { bubbles: true })); }
      await esperar(80);
    }
    await esperar(200);
    const bc = document.querySelector("#compare-btn");
    if (bc) { bc.disabled = false; bc.click(); }
    await esperar(1200);
"""

PASOS_DIAGRAMA = PASOS_COMPARACION + """
    // La pestana del diagrama de diferencias.
    const tabs = [...document.querySelectorAll('[role="tab"], .tab, .tabs button')];
    const td = tabs.find((t) => /diagram/i.test(t.textContent || ""));
    if (td) td.click();
    await esperar(1200);
    // Encajar el diagrama y subir la vista para que el lienzo ocupe la foto:
    // lo interesante aqui es el diagrama, no la cabecera.
    const rv = [...document.querySelectorAll("button")].find((b) => /reset view/i.test(b.title || ""));
    if (rv) rv.click();
    await esperar(400);
    // Sin desplazar la pagina: la cabecera es fija y al subir la vista deja un
    // hueco negro arriba. Se le da altura a la ventana y ya.
    await esperar(600);
"""

BASES = SP


def crear_bases():
    """Dos SQLite con diferencias de verdad, para que la captura ensene algo.

    No son un juguete: llevan una vista que depende de otra vista (para que se
    vea la ordenacion por dependencias), una columna calculada, una UNIQUE, una
    restriccion CHECK con nombre y una tabla que sobra en el destino. Es lo que
    hace que la captura muestre las cuatro situaciones a la vez.
    """
    import sqlite3

    if not os.path.isdir(SP):
        os.makedirs(SP)
    for n in ("a.db", "b.db"):
        if os.path.exists(SP + n):
            os.remove(SP + n)

    a = sqlite3.connect(SP + "a.db")
    a.executescript("""
    CREATE TABLE customer (
      id text NOT NULL PRIMARY KEY, tax_id varchar(20), legal_name varchar(200) NOT NULL,
      email varchar(120), created_at text NOT NULL DEFAULT (datetime('now')));
    CREATE UNIQUE INDEX ux_customer_email ON customer (email);
    CREATE TABLE sales_order (
      id text NOT NULL PRIMARY KEY, customer_id text NOT NULL REFERENCES customer (id),
      ordered_at text NOT NULL, status varchar(1) NOT NULL DEFAULT 'A',
      net_total decimal(18,2) NOT NULL DEFAULT 0, tax_total decimal(18,2) NOT NULL DEFAULT 0,
      grand_total decimal(18,2) GENERATED ALWAYS AS (net_total + tax_total) STORED,
      CONSTRAINT ck_sales_order_status CHECK (status IN ('A','B','C')));
    CREATE INDEX ix_sales_order_customer ON sales_order (customer_id);
    CREATE TABLE order_line (
      order_id text NOT NULL REFERENCES sales_order (id), line_no integer NOT NULL,
      product_id text NOT NULL, quantity integer NOT NULL, unit_price decimal(18,2) NOT NULL,
      PRIMARY KEY (order_id, line_no));
    CREATE TABLE audit_log (
      id integer PRIMARY KEY AUTOINCREMENT, at text NOT NULL,
      who varchar(80) NOT NULL, what text NOT NULL);
    CREATE VIEW v_order_summary AS
      SELECT o.id, o.customer_id, o.grand_total, count(l.line_no) AS lines
        FROM sales_order o LEFT JOIN order_line l ON l.order_id = o.id GROUP BY o.id;
    CREATE VIEW v_top_customer AS
      SELECT customer_id, sum(grand_total) AS total FROM v_order_summary GROUP BY customer_id;
    """)
    a.executemany(
        "INSERT INTO customer (id, tax_id, legal_name, email, created_at) VALUES (?,?,?,?,?)",
        [("5a1c-0001", "20100047218", "Andes Trading S.A.C.", "ops@andestrading.pe", "2026-01-14 09:12:00"),
         ("5a1c-0002", "20512333118", "Pacific Foods E.I.R.L.", "compras@pacific.pe", "2026-02-03 16:40:00"),
         ("5a1c-0003", "20600911234", "Cordillera Retail S.A.", "admin@cordillera.pe", "2026-03-22 11:05:00")])
    a.commit()
    a.close()

    b = sqlite3.connect(SP + "b.db")
    b.executescript("""
    CREATE TABLE customer (
      id text NOT NULL PRIMARY KEY, tax_id varchar(11), legal_name varchar(200) NOT NULL,
      created_at text NOT NULL DEFAULT (datetime('now')));
    CREATE TABLE sales_order (
      id text NOT NULL PRIMARY KEY, customer_id text NOT NULL REFERENCES customer (id),
      ordered_at text NOT NULL, status varchar(1) NOT NULL DEFAULT 'A',
      net_total decimal(18,2) NOT NULL DEFAULT 0, tax_total decimal(18,2) NOT NULL DEFAULT 0);
    CREATE INDEX ix_sales_order_customer ON sales_order (customer_id);
    CREATE TABLE order_line (
      order_id text NOT NULL REFERENCES sales_order (id), line_no integer NOT NULL,
      product_id text NOT NULL, quantity integer NOT NULL, unit_price decimal(18,2) NOT NULL,
      PRIMARY KEY (order_id, line_no));
    CREATE TABLE legacy_import (id integer PRIMARY KEY, blob text);
    CREATE VIEW v_order_summary AS
      SELECT o.id, o.customer_id, count(l.line_no) AS lines
        FROM sales_order o LEFT JOIN order_line l ON l.order_id = o.id GROUP BY o.id;
    """)
    b.executemany(
        "INSERT INTO customer (id, tax_id, legal_name, created_at) VALUES (?,?,?,?)",
        [("5a1c-0001", "20100047218", "Andes Trading SAC", "2026-01-14 09:12:00"),
         ("5a1c-0002", "20512333118", "Pacific Foods E.I.R.L.", "2026-02-03 16:40:00"),
         ("5a1c-0009", "20777000111", "Baja de 2024 S.A.", "2024-08-01 08:00:00")])
    b.commit()
    b.close()
    print("a.db y b.db en " + SP)



def comparacion_real():
    with io.open(BASES + "comparacion.json", encoding="utf-8") as f:
        return f.read().strip()


if __name__ == "__main__":
    import sys as _s
    cual = _s.argv[1] if len(_s.argv) > 1 else "disenador"
    if cual == "bases":
        crear_bases()
    elif cual == "disenador":
        generar("_captura.html", PASOS_DISENADOR)
    else:
        pasos = (PASOS_COMPARACION if cual == "comparacion" else PASOS_DIAGRAMA)
        # Barras NORMALES: la ruta acaba dentro de una cadena de JavaScript, y
        # en Windows `C:\\Proyectos\\target\\...` se cuela sin escapar —el `\\t`
        # se vuelve un tabulador y el resto de barras desaparecen—. SQLite
        # entiende las dos formas.
        ra = (BASES + "a.db").replace("\\", "/")
        rb = (BASES + "b.db").replace("\\", "/")
        pasos = pasos.replace("__A__", ra).replace("__B__", rb)
        generar("_captura_%s.html" % cual, pasos, comparacion_real())

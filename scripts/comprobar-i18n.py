#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Comprueba que las traducciones estén completas y emparejadas.

Es la comprobación que se venía haciendo A MANO en cada commit, y por eso está
aquí: una clave que falta no rompe nada que un test note —la interfaz enseña el
identificador crudo, `field.trustCert` en vez de un texto— así que no se
descubre compilando ni pasando los tests, sino mirando la pantalla en el idioma
que nadie mira. Es justo el error que una máquina encuentra y una persona no.

Tres cosas:

1. Cada clave aparece EXACTAMENTE dos veces: una en español y una en inglés. Ni
   una (falta un idioma) ni tres (alguien duplicó dentro de un bloque, y entonces
   gana la última y la otra no se usa nunca).
2. Cada clave que el código PIDE está definida, venga de `t("…")`, de un
   `data-i18n` del HTML o de una clave de validación del diseñador.
3. Al revés no se comprueba: una clave definida y sin usar es basura, pero
   borrarla por las bravas rompería una rama que sí la usa.
"""

import collections
import io
import os
import re
import sys

RAIZ = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def leer(rel):
    with io.open(os.path.join(RAIZ, rel), encoding="utf-8") as f:
        return f.read()


def main():
    js = leer("src/main.js")
    html = leer("src/index.html")

    definidas = collections.Counter(
        re.findall(r'^\s*"([a-z][A-Za-z0-9_]*\.[A-Za-z0-9_]+)":', js, re.M)
    )
    usadas = (
        set(re.findall(r't\("([a-z][A-Za-z0-9_]*\.[A-Za-z0-9_]+)"\)', js))
        | set(re.findall(r'data-i18n="([^"]+)"', html))
        | set(re.findall(r'data-i18n-ph="([^"]+)"', html))
        # Las de validación del diseñador no pasan por `t("…")` literal: el
        # problema guarda la clave y la plantilla la traduce después.
        | set(re.findall(r'"(dz\.v[A-Za-z0-9_]+)"', js))
    )

    fallos = []

    sueltas = sorted(k for k, n in definidas.items() if n != 2)
    if sueltas:
        fallos.append(
            "Claves sin pareja (deberían estar las dos veces, es y en):\n"
            + "\n".join("  %s: %d vez/veces" % (k, definidas[k]) for k in sueltas)
        )

    sin_definir = sorted(usadas - set(definidas))
    if sin_definir:
        fallos.append(
            "Claves que el código pide y nadie define (saldría el identificador crudo):\n"
            + "\n".join("  " + k for k in sin_definir)
        )

    if fallos:
        print("\n\n".join(fallos))
        print("\n%d clave(s) distinta(s) definidas." % len(definidas))
        return 1

    print("%d claves, todas emparejadas y todas las usadas definidas." % len(definidas))
    return 0


if __name__ == "__main__":
    sys.exit(main())

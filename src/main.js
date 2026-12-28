// ---------------------------------------------------------------------------
// Schemir — lógica de la interfaz (bilingüe ES/EN).
// Backend (Tauri): test_connection, compare_databases -> {comparison, script, diagram_a, diagram_b}, save_text_file.
// ---------------------------------------------------------------------------

const SVGNS = "http://www.w3.org/2000/svg";

// ===========================================================================
// i18n — diccionario de recursos (equivalente ligero a los .resx de .NET)
// ===========================================================================
const I18N = {
  es: {
    "app.subtitle": "Comparador de objetos de base de datos",
    "app.tagline": "alternativa a SSDT",
    "theme.light": "Claro",
    "theme.dark": "Oscuro",
    "theme.system": "Sistema",
    "mode.compare": "Comparar",
    "mode.design": "Diseñar",
    "dz.dialect": "Dialecto",
    "dz.exportSql": "Exportar SQL",
    "dz.exportPrisma": "Exportar Prisma",
    "dz.clearConfirm": "¿Borrar todo el modelo del diseñador?",
    "dz.empty": "Añade una tabla para empezar tu modelo.",
    "dz.relations": "Relaciones (claves foráneas)",
    "dz.treeHead": "Modelo",
    "dz.findPh": "Buscar en el modelo\u2026",
    "dz.findTitle": "Ctrl+F. Busca por nombre de tabla, de columna, de relaci\u00f3n o de dominio",
    "dz.findNone": "No hay nada que coincida.",
    "dz.treeResize": "Arrastra para cambiar el ancho; doble clic para el de siempre",
    "dz.mNew": "Nuevo",
    "dz.mNewHint": "Vac\u00eda el lienzo y empieza de cero",
    "dz.mbModel": "Modelo",
    "dz.mbInsert": "Insertar",
    "dz.mbEdit": "Editar",
    "dz.mUndo": "Deshacer",
    "dz.mUndoHint": "Ctrl+Z \u00b7 quita el \u00faltimo cambio",
    "dz.mRedo": "Rehacer",
    "dz.mRedoHint": "Ctrl+Y \u00b7 devuelve lo que quitaste",
    "dz.mSelAll": "Marcar todas",
    "dz.mSelAllHint": "Ctrl+E \u00b7 todas las tablas que se ven",
    "dz.mAlign": "Alinear",
    "dz.mAlignHint": "Marca dos tablas o m\u00e1s",
    "dz.alLeft": "A la izquierda",
    "dz.alCenterV": "Centrar en vertical",
    "dz.alRight": "A la derecha",
    "dz.alTop": "Arriba",
    "dz.alCenterH": "Centrar en horizontal",
    "dz.alBottom": "Abajo",
    "dz.alDistH": "Repartir el hueco a lo ancho",
    "dz.alDistV": "Repartir el hueco a lo alto",
    "dz.stMarked": "{n} tablas marcadas",
    "dz.mCopy": "Copiar las tablas marcadas",
    "dz.mCopyHint": "Ctrl+C \u00b7 con sus relaciones, dominios y esquemas",
    "dz.mPaste": "Pegar",
    "dz.mPasteHint": "Ctrl+V \u00b7 tambi\u00e9n en otro modelo",
    "dz.stCopied1": "1 tabla copiada",
    "dz.stCopied": "{n} tablas copiadas",
    "dz.stCutRel1": "1 relaci\u00f3n se queda fuera",
    "dz.stCutRels": "{n} relaciones se quedan fuera",
    "dz.stPasted1": "1 tabla pegada",
    "dz.stPasted": "{n} tablas pegadas",
    "dz.stDomKept1": "1 dominio ya exist\u00eda y se respeta el de aqu\u00ed",
    "dz.stDomKept": "{n} dominios ya exist\u00edan y se respetan los de aqu\u00ed",
    "dz.stAlien1": "el tipo {t} no es de este motor",
    "dz.stAliens": "{n} tipos no son de este motor: {t}",
    "dz.mbView": "Ver",
    "dz.mbDb": "Base de datos",
    "dz.examplesPlain": "Ejemplos",
    "dz.mNaming": "Nomenclatura\u2026",
    "dz.mRead": "Leer de una base de datos\u2026",
    "dz.mCmp": "Comparar el modelo con una base\u2026",
    "dz.mCmpHint": "Qu\u00e9 habr\u00eda que cambiar en la base para que diga lo que dice el modelo",
    "dz.cmpModel": "Modelo",
    "dz.cmpEmpty": "No hay nada que comparar: el modelo est\u00e1 vac\u00edo.",
    "dz.cmpWait": "Comparando el modelo con la base\u2026",
    "dz.cmpFail": "No se ha podido comparar con la base de datos.",
    "dz.mReadHint": "Trae un esquema que ya existe, con las conexiones del comparador",
    "dz.mReadA": "Conexi\u00f3n A",
    "dz.mReadB": "Conexi\u00f3n B",
    "dz.mReadEmpty": "Config\u00farala antes en la pantalla Comparar",
    "dz.readNoConn": "Esa conexi\u00f3n todav\u00eda no apunta a ninguna base. Config\u00farala en la pantalla Comparar.",
    "dz.readConfirm": "Leer {t} reemplaza el modelo que tienes abierto. \u00bfSigo?",
    "dz.readWait": "Leyendo la base de datos\u2026",
    "dz.readFail": "No se ha podido leer la base de datos.",
    "dz.mRelation": "Relaci\u00f3n",
    "dz.mIdent": "Identificadora",
    "dz.mNoIdent": "No identificadora",
    "dz.mM2M": "Muchos a muchos",
    "dz.mPanel": "Panel del modelo",
    "dz.mLayout": "Organizar autom\u00e1ticamente",
    "dz.mLayoutHint": "Coloca las tablas en capas, los padres arriba",
    "dz.mDetail": "Nivel de detalle",
    "dz.mZoom": "Zoom",
    "dz.mZoomIn": "Acercar",
    "dz.mZoomOut": "Alejar",
    "dz.mZoom100": "Tama\u00f1o real",
    "dz.mFull": "Pantalla completa",
    "dz.mMap": "Mapa del modelo",
    "dz.mMapHint": "Para moverte: pulsa o arrastra dentro",
    "dz.mFullHint": "Solo el lienzo. Esc para volver",
    "dz.mZoomFit": "Ajustar el modelo",
    "dz.mZoomFitHint": "Lo m\u00e1s grande que quepa entero",
    "dz.mDetAll": "Todo",
    "dz.mDetAllHint": "Todas las columnas, con su tipo",
    "dz.mDetKeys": "Solo las claves",
    "dz.mDetKeysHint": "Las primarias y las for\u00e1neas",
    "dz.mDetName": "Solo el nombre",
    "dz.mDetNameHint": "Para ver el modelo entero de una vez",
    "dz.tipLayout": "Organizar autom\u00e1ticamente",
    "dz.tipTable": "Tabla nueva",
    "dz.tipSchema": "Esquema nuevo",
    "dz.tipExport": "Exportar",
    "dz.openModelHint": "Lee un .xml de Schemir",
    "dz.mImportPrisma": "Importar Prisma…",
    "dz.mImportPrismaHint": "Lee un schema.prisma y lo trae como modelo",
    "dz.piNoModels": "El archivo no tiene ningún `model`. ¿Seguro que es un schema.prisma?",
    "dz.piFail": "No se pudo leer el archivo de Prisma",
    "dz.piTitle": "Esquema de Prisma importado",
    "dz.piSummary": "{n} tablas y {r} relaciones.",
    "dz.piClean": "Entró entero: el archivo decía todo lo que hace falta.",
    "dz.piHeading": "Lo que se supuso o no se pudo traer:",
    "dz.piGuessType1": "{c}: Prisma solo dice `{p}`, que no lleva ni tipo exacto ni longitud. Se puso `{s}`.",
    "dz.piGuessType": "Prisma solo dice `{p}` en {n} columnas, y eso no lleva ni tipo exacto ni longitud. Se puso `{s}`: {c}.",
    "dz.piNativeUnknown1": "{c}: el tipo nativo `{t}` no existe en este motor. Se eligió uno equivalente.",
    "dz.piNativeUnknown": "El tipo nativo `{t}` no existe en este motor, en {n} columnas. Se eligió uno equivalente: {c}.",
    "dz.piUnknownType1": "{c}: `{p}` no se parece a ningún tipo de este motor. Quedó como texto.",
    "dz.piUnknownType": "`{p}` no se parece a ningún tipo de este motor, en {n} columnas. Quedaron como texto: {c}.",
    "dz.piEnum1": "{c}: el enum `{e}` bajó a texto con una comprobación que acepta los mismos valores.",
    "dz.piEnum": "El enum `{e}` bajó a texto en {n} columnas, con una comprobación que acepta los mismos valores: {c}.",
    "dz.piCalcStored1": "{c}: el archivo no dice si la calculada va almacenada. En PostgreSQL es la única forma.",
    "dz.piCalcStored": "El archivo no dice si la calculada va almacenada, en {n} columnas. En PostgreSQL es la única forma: {c}.",
    "dz.piUpdatedAt1": "{c}: `@updatedAt` lo lleva Prisma al grabar, no la base. No tiene equivalente aquí.",
    "dz.piUpdatedAt": "{n} columnas con `@updatedAt`: lo lleva Prisma al grabar, no la base, así que no tiene equivalente aquí ({c}).",
    "dz.piView1": "`{c}` es una vista de Prisma. Entró como tabla: el diseñador no modela vistas.",
    "dz.piView": "{n} vistas de Prisma entraron como tablas: el diseñador no modela vistas ({c}).",
    "dz.piTypeBlock1": "`{c}` es un `type` incrustado, de Mongo. No tiene equivalente en una base relacional.",
    "dz.piTypeBlock": "{n} bloques `type` incrustados, de Mongo. No tienen equivalente en una base relacional ({c}).",
    "dz.piIgnored1": "`{c}` está marcada con `@@ignore` en Prisma. Aquí entró igual.",
    "dz.piIgnored": "{n} modelos marcados con `@@ignore` en Prisma. Aquí entraron igual ({c}).",
    "dz.piAndMore": " y {m} más",
    "dz.piManyToMany": "{a} y {b} se relacionan de muchos a muchos. Prisma no escribe la tabla de en medio, así que se creó `{t}`.",
    "dz.saveModelHint": "Escribe el modelo en un .xml",
    "dz.exportSqlHint": "El script que crea el modelo entero",
    "dz.exportPrismaHint": "El schema.prisma equivalente",
    "dz.ixAsc": "Ascendente — pulsa para que baje",
    "dz.ixDesc": "Descendente — pulsa para que suba",
    "dz.ixInclude": "Arrastra",
    "dz.ixIncludeHint": "Columnas que el índice lleva de paquete sin indexarlas (INCLUDE)",
    "dz.ixWhere": "Solo si",
    "dz.ixWhereHint": "Condición del índice: solo cubre las filas que la cumplen",
    "dz.ixWherePh": "activo = 1",
    "opt.ixExtras": "Índices: no mirar INCLUDE, WHERE ni DESC",
    "opt.ixExtrasHelp": "Compara los índices solo por sus columnas y si son únicos. Útil con un modelo antiguo que todavía no tiene esos datos: sin esto, el script recrearía el índice sin ellos.",
    "inf.col": "Columna",
    "inf.type": "Tipo",
    "inf.nulls": "Nulos",
    "inf.default": "Por defecto",
    "inf.key": "Clave",
    "inf.def": "Definici\u00f3n",
    "inf.indexes": "\u00cdndices",
    "inf.checks": "Comprobaciones",
    "inf.rels": "Relaciones",
    "inf.unique": "\u00fanico",
    "inf.domain": "dominio",
    "inf.auto": "auto",
    "inf.pointsTo": "apunta a",
    "inf.receives": "recibe de",
    "inf.engine": "Motor",
    "inf.view": "Vista",
    "inf.viewLogical": "l\u00f3gica",
    "inf.viewPhysical": "f\u00edsica",
    "inf.tables": "tablas",
    "inf.columns": "columnas",
    "inf.relations": "relaciones",
    "inf.indexN": "\u00edndices",
    "inf.diagram": "Diagrama",
    "inf.hTables": "Tablas",
    "inf.hOutside": "Relaciones fuera del \u00e1rea",
    "inf.outsideNote": "Tienen un extremo dentro y el otro fuera, as\u00ed que no salen en el diagrama.",
    "inf.hDomains": "Dominios",
    "inf.name": "Nombre",
    "inf.footer": "Generado por Schemir.",
    "inf.all": "Modelo completo",
    "inf.areaWarn": "<b>Este informe documenta solo el \u00e1rea \u00ab{area}\u00bb</b>, no el modelo entero: trae {n} de las {total} tablas. El diagrama y las listas de abajo son de esa \u00e1rea.",
    "dz.infEmpty": "No hay nada que documentar: el modelo est\u00e1 vac\u00edo.",
    "dz.infSave": "Guardar el informe",
    "dz.infDone": "Informe guardado",
    "dz.infFail": "No se pudo guardar el informe.",
    "dz.exportInf": "Informe del modelo (HTML)",
    "dz.exportInfHint": "Un documento con las tablas, sus columnas, sus relaciones y el diagrama dentro",
    "dz.exportSvg": "Exportar diagrama (SVG)",
    "dz.exportSvgHint": "La imagen de lo que ves, para un documento",
    "dz.svgSave": "Guardar el diagrama",
    "dz.svgDone": "Diagrama guardado",
    "dz.svgFail": "No se pudo guardar el diagrama.",
    "dz.svgEmpty": "No hay diagrama que exportar: no se ve ninguna tabla.",
    "dz.ejSeguridad": "Seguridad (usuarios y permisos)",
    "dz.ejSeguridadHint": "Usuario, rol y permiso, con sus dos tablas de cruce",
    "dz.ejVentas": "Ventas",
    "dz.ejVentasHint": "Cliente, pedido, l\u00ednea y producto",
    "dz.ejContenido": "Contenido",
    "dz.ejContenidoHint": "Autor, art\u00edculo y etiquetas",
    "dz.ejLoad": "Carga un modelo de ejemplo. El que est\u00e9 abierto se pierde. \u00bfSeguir?",
    "dz.emptyNoModel": "Sin tablas: exporta cuando tengas alguna",
    "dz.verb": "Frase del padre a la hija",
    "dz.verbInv": "Frase de la hija al padre",
    "dz.verbPh": "contiene",
    "dz.verbInvPh": "pertenece a",
    "dz.issues": "Problemas",
    "dz.stError1": "1 error",
    "dz.stErrors": "{n} errores",
    "dz.stWarn1": "1 aviso",
    "dz.stWarns": "{n} avisos",
    "dz.issuesErr": "Errores",
    "dz.issuesWarn": "Avisos",
    "dz.vTableNoName": "Una tabla sin nombre",
    "dz.vTableDup": "{t}: hay otra tabla con este nombre",
    "dz.vTableNoCols": "{t}: sin columnas",
    "dz.vTableNoPk": "{t}: sin clave primaria",
    "dz.vColNoName": "{t}: una columna sin nombre",
    "dz.vColDup": "{q}: la columna est\u00e1 dos veces",
    "dz.vColNoType": "{q}: sin tipo",
    "dz.vTypeUnknown": "{q}: \u00ab{x}\u00bb no es un tipo de {m}",
    "dz.vTypeOld": "{q}: {x} est\u00e1 desaconsejado; mejor {y}",
    "dz.vTypeTooNew": "{q}: {x} exige {r} y el objetivo es {v}",
    "dz.vArgNeeded": "{q}: {x} exige una longitud",
    "dz.vArgNotNum": "{q}: \u00ab{a}\u00bb no es una longitud",
    "dz.vArgMax": "{q}: {x} admite hasta {n}, no {a}",
    "dz.vScale": "{q}: la escala {b} pasa de la precisi\u00f3n {a}",
    "dz.vArgNone": "{q}: {x} no lleva par\u00e9ntesis",
    "dz.vArg1": "{q}: {x} lleva una sola cifra",
    "dz.vRelLost": "{n}: le falta una de las dos tablas",
    "dz.vRelNoCol": "{n}: {t} ya no tiene la columna {c}",
    "dz.vRelType": "{n}: {c} es {x} y {pc} es {px}",
    "dz.vRelAuto": "{n}: {c} la hereda la relaci\u00f3n y adem\u00e1s la genera el motor",
    "dz.vRelNoKey": "{n}: {t} no tiene clave primaria a la que apuntar",
    "dz.vRelKey": "{n}: tiene que apuntar a la clave completa de {t} ({k})",
    "dz.vDomType": "{d}: \u00ab{x}\u00bb no es un tipo de {m}",
    "dz.area": "\u00c1rea",
    "dz.areaAll": "Todo el modelo",
    "dz.areas": "\u00c1reas tem\u00e1ticas",
    "dz.areaNew": "\u00c1rea nueva",
    "dz.areaTitle": "\u00c1rea tem\u00e1tica",
    "dz.areaName": "Nombre del \u00e1rea",
    "dz.areaDup": "Ya hay un \u00e1rea con ese nombre",
    "dz.areaDel": "\u00bfBorrar el \u00e1rea {t}? Las tablas no se tocan.",
    "dz.areaMembers": "Tablas del \u00e1rea",
    "dz.areaFilter": "Filtrar\u2026",
    "dz.areaRelated": "+ Las relacionadas",
    "dz.areaRelatedHint": "A\u00f1ade las tablas que tienen una relaci\u00f3n con alguna de las marcadas.",
    "dz.areaEmpty": "Esta \u00e1rea todav\u00eda no tiene ninguna tabla.",
    "dz.areaOut1": "1 relaci\u00f3n sale del \u00e1rea",
    "dz.areaOut": "{n} relaciones salen del \u00e1rea",
    "dz.areaRemove": "Quitar del \u00e1rea",
    "dz.areaNone": "sin \u00e1reas",
    "dz.naming": "Nomenclatura",
    "dz.nmTitle": "Nombres f\u00edsicos a partir de los l\u00f3gicos",
    "dz.nmCase": "Forma",
    "dz.nmMax": "Largo m\u00e1ximo",
    "dz.nmMaxNone": "sin l\u00edmite",
    "dz.nmWords": "Glosario",
    "dz.nmWordsHint": "Una palabra por fila. Sin abreviatura, la palabra se cae del nombre.",
    "dz.nmFrom": "Palabra",
    "dz.nmTo": "Abreviatura",
    "dz.nmDrop": "(se cae)",
    "dz.nmAdd": "+ Palabra",
    "dz.nmScope": "Aplicar a",
    "dz.nmTables": "Tablas",
    "dz.nmCols": "Columnas",
    "dz.nmPreview": "Lo que va a cambiar",
    "dz.nmNone": "Nada que cambiar. Los nombres f\u00edsicos se derivan de los l\u00f3gicos, y aqu\u00ed no hay ninguno que derive en algo distinto.",
    "dz.nmClash": "choca con otro",
    "dz.nmApply": "Aplicar",
    "dz.nmSave": "Guardar reglas",
    "dz.nmCount": "{n} cambios",
    "dz.nmCount1": "1 cambio",
    "dz.nmWordDel": "\u00bfQuitar {t} del glosario?",
    "dz.indexes": "\u00cdndices",
    "dz.ixAdd": "+ \u00cdndice",
    "dz.ixName": "Nombre del \u00edndice",
    "dz.ixUnique": "\u00fanico",
    "dz.ixCol": "+ columna",
    "dz.ixNone": "Sin \u00edndices.",
    "dz.ixDel": "Quitar el \u00edndice",
    "dz.ixDelCol": "Quitar la columna del \u00edndice",
    "dz.thDefault": "por defecto",
    "dz.thNote": "definición",
    "dz.tableNote": "Definición de la tabla",
    "dz.noteHint": "Qué es esta tabla y para qué sirve",
    "dz.noteCol": "Qué guarda esta columna",
    "dz.vNoteLong": "{x}: la definición pasa de {n} caracteres y MySQL la corta al crear",
    "dz.defEg": "0, 'A', GETDATE()",
    "dz.defHint": "El valor que pone el motor cuando la fila llega sin este dato. Se escribe tal cual va al SQL.",
    "dz.defAuto": "El valor lo pone el generador de la columna.",
    "dz.defDomain": "El valor por defecto es del dominio.",
    "dz.checks": "Comprobaciones",
    "dz.chkAdd": "+ Comprobación",
    "dz.chkExpr": "La condición que toda fila tiene que cumplir",
    "dz.chkNone": "Sin comprobaciones.",
    "dz.chkDel": "Quitar la comprobación",
    "dz.vIxEmpty": "{t}: el \u00edndice {x} no tiene columnas",
    "dz.vIxDup": "{t}: hay dos \u00edndices llamados {x}",
    "dz.vIxCol": "{t}: el \u00edndice {x} nombra {c}, que no existe",
    "dz.vIxPk": "{t}: el \u00edndice {x} repite la clave primaria, que ya trae el suyo",
    "dz.vFkNoIx": "{n}: la for\u00e1nea de {t} no tiene \u00edndice",
    "dz.vChkEmpty": "{x}: la comprobación no dice nada",
    "dz.vChkDup": "{x}: hay otra comprobación con este nombre",
    "dz.vChkCol": "{x}: no nombra ninguna columna de {t}",
    "dz.vCalcEmpty": "{q}: es calculada y no tiene expresión",
    "dz.vCalcCol": "{q}: su expresión no nombra ninguna otra columna de la tabla",
    "dz.vCalcSelf": "{q}: su expresión se nombra a sí misma",
    "dz.vCalcPk": "{q}: una calculada en la clave primaria tiene que ser guardada",
    "dz.vChkMy": "{t}: MySQL hace cumplir las comprobaciones desde 8.0.16 y MariaDB desde 10.2.1; antes las acepta y no las aplica",
    "dz.vDefAuto": "{q}: tiene valor por defecto y además lo genera el motor",
    "dz.vAutoMany": "{t}: {n} columnas las genera el motor y {x} solo admite {m} por tabla",
    "dz.vAutoKey": "{t}: {c} la genera el motor, y {x} exige que encabece un \u00edndice o la primaria",
    "dz.vAutoPk": "{t}: {c} la genera el motor, y {x} solo cabe sobre la clave primaria, ella sola",
    "dz.vDefQuote": "{q}: «{x}» es texto sin comillas",
    "dz.domains": "Dominios",
    "dz.domainNew": "Dominio nuevo",
    "dz.domainTitle": "Dominio",
    "dz.domainCheck": "regla (CHECK)",
    "dz.domainCheckHint": "La columna se llama VALUE aqu\u00ed dentro; al generar se cambia por su nombre.",
    "dz.domainNote": "definici\u00f3n",
    "dz.domainNotePh": "Para qu\u00e9 sirve este dominio",
    "dz.vDomNoValue": "El dominio \u00ab{d}\u00bb tiene una regla que no nombra VALUE: se escribir\u00e1 igual en cada columna que lo use.",
    "inf.rule": "Regla",
    "dz.domainName": "Nombre del dominio",
    "dz.domainAdd": "Dominio nuevo",
    "dz.domainUsed": "{n} columnas lo usan",
    "dz.domainUsed1": "1 columna lo usa",
    "dz.domainFree": "no lo usa ninguna columna",
    "dz.domainDel": "{t}: quitarlo deja a sus columnas con el tipo que tienen ahora. ¿Seguir?",
    "dz.domainDup": "Ya hay un dominio con ese nombre.",
    "dz.viewLogical": "Lógico",
    "dz.viewPhysical": "Físico",
    "dz.viewLogicalHint": "Vista lógica: nombres de negocio, sin tipos de motor",
    "dz.logicalName": "Nombre lógico",
    "dz.logicalCol": "lógico",
    "dz.sameAsPhysical": "igual que el físico",
    "dz.color": "Color",
    "dz.cNone": "sin color",
    "dz.cBlue": "azul",
    "dz.cCyan": "cian",
    "dz.cGreen": "verde",
    "dz.cAmber": "ámbar",
    "dz.cRed": "rojo",
    "dz.cViolet": "violeta",
    "dz.cGray": "gris",
    "dz.toolSelect": "Seleccionar \u00b7 arrastra el lienzo para moverte, May\u00fas para un marco",
    "dz.toolTable": "Tabla nueva · pulsa en el lienzo",
    "dz.toolIdent": "Relación identificadora · la clave entra en la primaria de la hija",
    "dz.toolNoIdent": "Relación no identificadora · la clave queda fuera de la primaria",
    "dz.toolM2M": "Muchos a muchos · crea la tabla puente",
    "dz.toolHint": "Arrastra del padre a la hija",
    "dz.relType": "Tipo de relación",
    "dz.typeIdent": "identificadora (la clave entra en la primaria)",
    "dz.typeNoIdent": "no identificadora (la clave queda fuera)",
    "dz.bridgeMade": "{t}: tabla puente creada con las dos claves.",
    "dz.treeTables": "Tablas",
    "dz.treeRels": "Relaciones",
    "dz.treeSchemas": "Esquemas",
    "dz.treeEmpty": "El modelo está vacío.",
    "dz.stCols": "{n} columnas",
    "dz.stCol1": "1 columna",
    "dz.stRels": "{n} relaciones",
    "dz.stRel1": "1 relación",
    "dz.stTables": "{n} tablas",
    "dz.stTable1": "1 tabla",
    "dz.addRel": "Añadir relación",
    "dz.addCol": "columna",
    "dz.colName": "nombre",
    "dz.colType": "tipo",
    "dz.thAuto": "valor automático",
    "dz.delTable": "Eliminar tabla",
    "dz.save": "Guardar",
    "dz.sqlTitle": "SQL del modelo",
    "dz.prismaTitle": "Esquema Prisma",
    "dz.schema": "Esquema",
    "dz.tableTitle": "Tabla",
    "dz.tabCols": "Columnas",
    "dz.tableName": "Nombre de la tabla",
    "dz.editCols": "Editar columnas",
    "dz.editHint": "Doble clic para editar las columnas",
    "dz.close": "Cerrar",
    "dz.up": "Subir",
    "dz.down": "Bajar",
    "dz.delCol": "Quitar la columna",
    "dz.noCols": "Sin columnas.",
    "dz.autoId": "contador que lleva el motor",
    "dz.autoUuid": "identificador único que genera el motor",
    "dz.autoHint": "Valor que pone el motor al insertar la fila",
    "dz.autoCalc": "La calcula el motor a partir de otras columnas de la fila",
    "dz.autoCalcL": "calculada",
    "dz.autoCalcStoredL": "calculada · guardada",
    "dz.calcEg": "precio * cantidad",
    "dz.calcHint": "Expresión de la que sale el valor. No se interpreta: se escribe en el SQL tal cual",
    "inf.calc": "calculada",
    "dz.move": "Arrastra para mover la tabla",
    "dz.resize": "Tira para cambiar el tamaño · doble clic para el natural",
    "dz.openModel": "Abrir modelo",
    "dz.saveModel": "Guardar modelo",
    "dz.openConfirm": "\u00bfAbrir el modelo del archivo? Se reemplaza el que tienes en pantalla.",
    "dz.badXml": "El archivo no es XML v\u00e1lido.",
    "dz.notModel": "El archivo no es un modelo de Schemir (falta el elemento schemir-model).",
    "dz.emptyModel": "El modelo del archivo no tiene ninguna tabla.",
    "dz.newSchema": "+ nuevo esquema\u2026",
    "dz.newSchemaTitle": "Nuevo esquema",
    "dz.schemaName": "Nombre del esquema",
    "dz.schemaOf": "Esquema al que pertenece la tabla",
    "dz.version": "Versi\u00f3n objetivo",
    "dz.versionNeeds": "Este modelo corre en {m} {r} o superior.",
    "dz.versionTooOld": "Elegiste {m} {v}, pero el modelo exige {r} o superior.",
    "dz.needsVersion": "{x} existe desde {v}, m\u00e1s nuevo que la versi\u00f3n elegida.",
    "dz.deprecated": "Desaconsejado: usa {x}.",
    "dz.overMax": "El motor admite hasta {n}.",
    "dz.typeOther": "otro\u2026",
    "dz.length": "long.",
    "dz.precision": "prec.",
    "dz.scale": "esc.",
    "dz.maxHint": "Sin l\u00edmite de longitud: varchar(max)",
    "dz.dragHint": "Arrastra de esta clave a la tabla que la hereda",
    "dz.relTitle": "Relaci\u00f3n (clave for\u00e1nea)",
    "dz.relName": "Nombre de la relaci\u00f3n",
    "dz.relMigrate": "{p} baja a {t} como",
    "dz.onDelete": "Al borrar el padre",
    "dz.onUpdate": "Al actualizar el padre",
    "dz.relEdit": "Pulsa para cambiarla",
    "dz.relHint": "Arrastra del punto de la clave del padre a la tabla hija: la clave entera baja sola, aunque sea compuesta.",
    "dz.noRels": "Todav\u00eda no hay ninguna relaci\u00f3n.",
    "dz.cat.number": "N\u00fameros",
    "dz.cat.text": "Texto",
    "dz.cat.date_time": "Fecha y hora",
    "dz.cat.binary": "Binario",
    "dz.cat.boolean": "Booleano",
    "dz.cat.other": "Otros",
    "btn.ok": "Aceptar",
    "btn.cancel": "Cancelar",
    "banner.noBackend": "⚠️ Esta interfaz necesita el backend. Ejecútala con cargo run o npm run tauri dev.",
    "card.origin": "Origen",
    "card.dest": "Destino",
    "field.server": "Servidor",
    "field.port": "Puerto",
    "field.database": "Base de datos",
    "field.user": "Usuario",
    "field.password": "Contraseña",
    "field.winAuth": "Autenticación de Windows",
    "field.trustCert": "Confiar en cualquier certificado del servidor",
    "field.caFile": "Certificado de CA (PEM)",
    "ph.caFile": "C:\\certs\\ca-empresa.pem",
    "aria.whatIsThis": "¿Qué significa esto?",
    "hint.tls": "Sin tildar, Schemir comprueba que el certificado lo firme una autoridad de confianza y que el nombre sea el del servidor al que llamas. Tíldala solo para un servidor con certificado autofirmado —lo normal en un SQL Server recién instalado— sabiendo lo que significa: seguirá cifrando, pero ya no comprueba con quién habla. Para una CA propia de la empresa, mejor el archivo de abajo.",
    "hint.sqlserver": "Con el puerto por defecto, Schemir se conecta como SSMS (memoria compartida o canalizaciones si el servidor es local). Escribe otro puerto solo si quieres forzar TCP.",
    "field.sqliteFile": "Archivo SQLite",
    "ph.database": "ventas",
    "ph.sqlitePath": "/ruta/a/base.db",
    "hint.sqlite": "Elige el archivo .db / .sqlite con «Examinar…» o pega la ruta.",
    "hint.mysql": "En MySQL / MariaDB el esquema ES la base de datos: se compara la que escribas aquí.",
    "btn.browse": "Examinar…",
    "btn.test": "Probar conexión",
    "conn.recent": "Recientes…",
    "conn.recentTitle": "Conexiones recientes (sin contraseña)",
    "btn.compare": "Comparar objetos",
    "btn.comparing": "Comparando…",
    "btn.comparingS": "Comparando… {s} s",
    "compare.working": "Leyendo el catálogo de las dos bases. En esquemas grandes puede tardar varios minutos.",
    "btn.copy": "Copiar",
    "btn.copied": "¡Copiado!",
    "btn.saveSql": "Guardar .sql",
    "status.testing": "Probando…",
    "compare.hint": "Prueba las conexiones de A y B para habilitar la comparación.",
    "cmp.open": "Abrir comparación…",
    "cmp.save": "Guardar comparación",
    "cmp.loaded": "✓ Comparación cargada. Reconecta (contraseñas) y compara.",
    "cmp.invalid": "El archivo no es una comparación de Schemir válida.",
    "opt.title": "Opciones de comparación",
    "opt.ignore": "Ignorar",
    "opt.case": "Mayúsculas/minúsculas",
    "opt.whitespace": "Espacios en blanco",
    "opt.comments": "Comentarios",
    "opt.colDefault": "Valor por defecto de columnas",
    "opt.compare": "Comparar",
    "opt.tables": "Tablas",
    "opt.views": "Vistas",
    "opt.procedures": "Procedimientos",
    "opt.functions": "Funciones",
    "opt.indexes": "Índices",
    "opt.fks": "Claves foráneas",
    "opt.checks": "Restricciones CHECK",
    "opt.pks": "Claves primarias",
    "opt.triggers": "Disparadores",
    "opt.objects": "Secuencias y tipos",
    "opt.grants": "Permisos",
    "opt.grantsHelp": "Apagado de serie: los usuarios de desarrollo y los de producción no son los mismos y no deben serlo. Los GRANT que falten se escriben; los REVOKE salen comentados, porque quitarle un permiso a alguien lo deja fuera de la base y eso no lo decide un generador.",
    "opt.safety": "Seguridad",
    "opt.blockDataLoss": "Bloquear ante posible pérdida de datos",
    "opt.blockDataLossHelp":
      "Antepone al script una comprobación que lo detiene si la tabla tiene filas, antes de quitar una columna o una tabla o de cambiar un tipo.",
    "step.connection": "Conexión",
    "step.comparison": "Comparación",
    "btn.back": "← Conexión",
    "tab.diff": "Diferencias",
    "tab.script": "Script de sincronización",
    "tab.data": "Datos de filas",
    "tab.diagram": "Diagrama",
    "data.table": "Tabla",
    "btn.compareData": "Comparar datos",
    "data.comparing": "Comparando…",
    "data.comparingS": "Comparando… {s} s",
    "data.working": "Leyendo las filas de las dos tablas…",
    "data.leftRows": "Filas solo en el origen",
    "data.rightRows": "Filas solo en el destino",
    "data.diffRows": "Filas distintas",
    "data.equalRows": "Filas iguales",
    "data.opInsert": "Nueva",
    "data.opUpdate": "Cambiada",
    "data.opDelete": "Sobrante",
    "data.gridMore": "Mostrando {0} de {1} filas con diferencias (el DML completo está abajo).",
    "data.wasLabel": "antes",
    "data.info": "DML para dejar los datos de B iguales que A · revísalo antes de ejecutarlo.",
    "data.none": "-- Sin diferencias de datos.",
    "data.cut": "El script est\u00e1 cortado: hay {n} diferencias y solo caben las primeras. Aplicarlo deja B a medias; vuelve a comparar despu\u00e9s para generar lo que falte.",
    "data.paged": "Tabla grande: se compar\u00f3 ley\u00e9ndola por pasadas. Las cuentas y el script son los mismos; lo \u00fanico que no se puede ense\u00f1ar aqu\u00ed son los valores anteriores de las filas que cambiaron.",
    "data.noTables": "No hay tablas en ambas bases.",
    "data.hint": "Elige una tabla y pulsa «Comparar datos».",
    "search.ph": "Buscar objeto…",
    "empty.filter": "No hay objetos que coincidan con el filtro.",
    "script.info": "SQL para dejar <b class=\"side-b-text\">B</b> igual que <b class=\"side-a-text\">A</b> · revísalo antes de ejecutarlo.",
    "script.none": "-- (sin cambios)",
    "btn.apply": "Aplicar a B",
    "apply.confirm": "¿Aplicar el script a la base de datos de destino? Esto la MODIFICA (crea, altera y elimina objetos). Haz un respaldo antes.",
    "apply.applying": "Aplicando…",
    "apply.done": "✓ Aplicado a B. Vuelve a comparar para confirmar.",
    "diagram.legend": "Diagrama entidad-relación · 🔑 PK · 🔗 FK",
    "diagram.sideDiff": "Diferencias",
    "diagram.sideA": "Origen",
    "diagram.sideB": "Destino",
    "diagram.empty": "No hay tablas para diagramar en este lado.",
    "diagram.noEngine": "No se pudo cargar el motor de diagrama.",
    "zoom.in": "Acercar",
    "zoom.out": "Alejar",
    "zoom.fit": "Ajustar a la vista",
    "zoom.full": "Pantalla completa",
    "btn.exportPng": "Exportar PNG",
    "btn.exportSvg": "Exportar SVG",
    "export.png": "Guardar el diagrama como imagen PNG",
    "export.svg": "Guardar el diagrama como SVG (vectorial)",
    "btn.report": "Exportar informe",
    "report.hint": "Guardar un informe HTML (imprimible a PDF)",
    "report.title": "Informe de comparación",
    "report.generated": "Generado",
    "report.objects": "Objetos con diferencias",
    "report.script": "Script de sincronización",
    "report.noChanges": "No se encontraron diferencias.",
    "sel.syncAll": "Sincronizar todo",
    "sel.count": "{0} de {1} objetos",
    "sel.include": "Incluir en la sincronización",
    "script.noneSel": "(no hay objetos marcados para sincronizar)",
    "apply.nothing": "No hay objetos marcados para aplicar.",
    "diag.field": "Campo",
    "diag.type": "Tipo de dato",
    "diag.key": "Clave",
    "detail.field": "Campo",
    "detail.a": "Origen",
    "detail.b": "Destino",
    "status.only_in_left": "Solo en el origen",
    "status.only_in_right": "Solo en el destino",
    "status.different": "Diferente",
    "status.equal": "Igual",
    "type.table": "Tabla",
    "type.view": "Vista",
    "type.procedure": "Procedimiento",
    "type.function": "Función",
    "type.primary_key": "Clave primaria",
    "type.index": "Índice",
    "type.foreign_key": "Clave foránea",
    "type.check": "Restricción",
    "type.trigger": "Disparador",
    "type.unique": "Restricción UNIQUE",
    "type.sequence": "Secuencia",
    "type.user_type": "Tipo",
    "type.grant": "Permiso",
    "err.noBackend": "Sin backend: abre la app con cargo run o npm run tauri dev (en un navegador normal no hay conexión a las bases).",
    "err.needDatabase": "Elige la base de datos: sin ella la conexión entra en la que el servidor tenga por defecto, que casi nunca es la que quieres comparar.",
    "status.pickDb": "Conectado al servidor · {n} bases disponibles: elige una en «Base de datos».",
    "status.noDbs": "Conectado al servidor, pero no hay ninguna base que puedas abrir.",
    "status.nDbs": "{n} bases",
    "db.connectFirst": "Conecta al servidor para ver las bases",
    "db.pick": "— elige una base —",
    "err.needPath": "Elige el archivo SQLite.",
  },
  en: {
    "app.subtitle": "Database object comparator",
    "app.tagline": "SSDT alternative",
    "theme.light": "Light",
    "theme.dark": "Dark",
    "theme.system": "System",
    "mode.compare": "Compare",
    "mode.design": "Design",
    "dz.dialect": "Dialect",
    "dz.exportSql": "Export SQL",
    "dz.exportPrisma": "Export Prisma",
    "dz.clearConfirm": "Clear the whole designer model?",
    "dz.empty": "Add a table to start your model.",
    "dz.relations": "Relations (foreign keys)",
    "dz.treeHead": "Model",
    "dz.findPh": "Search the model\u2026",
    "dz.findTitle": "Ctrl+F. Searches table, column, relationship and domain names",
    "dz.findNone": "Nothing matches that.",
    "dz.treeResize": "Drag to change the width; double-click for the usual one",
    "dz.mNew": "New",
    "dz.mNewHint": "Empties the canvas and starts from scratch",
    "dz.mbModel": "Model",
    "dz.mbInsert": "Insert",
    "dz.mbEdit": "Edit",
    "dz.mUndo": "Undo",
    "dz.mUndoHint": "Ctrl+Z \u00b7 takes back the last change",
    "dz.mRedo": "Redo",
    "dz.mRedoHint": "Ctrl+Y \u00b7 puts back what you took back",
    "dz.mSelAll": "Select all",
    "dz.mSelAllHint": "Ctrl+E \u00b7 every table on screen",
    "dz.mAlign": "Align",
    "dz.mAlignHint": "Select two tables or more",
    "dz.alLeft": "Left",
    "dz.alCenterV": "Center vertically",
    "dz.alRight": "Right",
    "dz.alTop": "Top",
    "dz.alCenterH": "Center horizontally",
    "dz.alBottom": "Bottom",
    "dz.alDistH": "Space out horizontally",
    "dz.alDistV": "Space out vertically",
    "dz.stMarked": "{n} tables selected",
    "dz.mCopy": "Copy the selected tables",
    "dz.mCopyHint": "Ctrl+C \u00b7 with their relationships, domains and schemas",
    "dz.mPaste": "Paste",
    "dz.mPasteHint": "Ctrl+V \u00b7 into another model too",
    "dz.stCopied1": "1 table copied",
    "dz.stCopied": "{n} tables copied",
    "dz.stCutRel1": "1 relationship is left behind",
    "dz.stCutRels": "{n} relationships are left behind",
    "dz.stPasted1": "1 table pasted",
    "dz.stPasted": "{n} tables pasted",
    "dz.stDomKept1": "1 domain already existed; this model's is kept",
    "dz.stDomKept": "{n} domains already existed; this model's are kept",
    "dz.stAlien1": "type {t} is not from this engine",
    "dz.stAliens": "{n} types are not from this engine: {t}",
    "dz.mbView": "View",
    "dz.mbDb": "Database",
    "dz.examplesPlain": "Examples",
    "dz.mNaming": "Naming standards\u2026",
    "dz.mRead": "Read from a database\u2026",
    "dz.mCmp": "Compare the model with a database\u2026",
    "dz.mCmpHint": "What the database would need so it says what the model says",
    "dz.cmpModel": "Model",
    "dz.cmpEmpty": "Nothing to compare: the model is empty.",
    "dz.cmpWait": "Comparing the model with the database\u2026",
    "dz.cmpFail": "Could not compare with the database.",
    "dz.mReadHint": "Brings in an existing schema, using the comparator connections",
    "dz.mReadA": "Connection A",
    "dz.mReadB": "Connection B",
    "dz.mReadEmpty": "Set it up on the Compare screen first",
    "dz.readNoConn": "That connection does not point at any database yet. Set it up on the Compare screen.",
    "dz.readConfirm": "Reading {t} replaces the model you have open. Go ahead?",
    "dz.readWait": "Reading the database\u2026",
    "dz.readFail": "The database could not be read.",
    "dz.mRelation": "Relationship",
    "dz.mIdent": "Identifying",
    "dz.mNoIdent": "Non-identifying",
    "dz.mM2M": "Many to many",
    "dz.mPanel": "Model panel",
    "dz.mLayout": "Arrange automatically",
    "dz.mLayoutHint": "Puts the tables in layers, parents on top",
    "dz.mDetail": "Detail level",
    "dz.mZoom": "Zoom",
    "dz.mZoomIn": "Zoom in",
    "dz.mZoomOut": "Zoom out",
    "dz.mZoom100": "Actual size",
    "dz.mFull": "Fullscreen",
    "dz.mMap": "Model map",
    "dz.mMapHint": "To move around: click or drag inside",
    "dz.mFullHint": "The canvas alone. Esc to come back",
    "dz.mZoomFit": "Fit the model",
    "dz.mZoomFitHint": "As big as it can be and still fit",
    "dz.mDetAll": "Everything",
    "dz.mDetAllHint": "Every column, with its type",
    "dz.mDetKeys": "Keys only",
    "dz.mDetKeysHint": "Primary and foreign keys",
    "dz.mDetName": "Name only",
    "dz.mDetNameHint": "For seeing the whole model at once",
    "dz.tipLayout": "Arrange automatically",
    "dz.tipTable": "New table",
    "dz.tipSchema": "New schema",
    "dz.tipExport": "Export",
    "dz.openModelHint": "Reads a Schemir .xml",
    "dz.mImportPrisma": "Import Prisma…",
    "dz.mImportPrismaHint": "Reads a schema.prisma into a model",
    "dz.piNoModels": "The file has no `model` block. Is it really a schema.prisma?",
    "dz.piFail": "Could not read the Prisma file",
    "dz.piTitle": "Prisma schema imported",
    "dz.piSummary": "{n} tables and {r} relations.",
    "dz.piClean": "Nothing was lost: the file said everything that was needed.",
    "dz.piHeading": "What was assumed or could not be brought over:",
    "dz.piGuessType1": "{c}: Prisma only says `{p}`, which carries neither an exact type nor a length. Used `{s}`.",
    "dz.piGuessType": "Prisma only says `{p}` for {n} columns, which carries neither an exact type nor a length. Used `{s}`: {c}.",
    "dz.piNativeUnknown1": "{c}: the native type `{t}` does not exist in this engine. An equivalent was chosen.",
    "dz.piNativeUnknown": "The native type `{t}` does not exist in this engine, in {n} columns. An equivalent was chosen: {c}.",
    "dz.piUnknownType1": "{c}: `{p}` matches no type in this engine. Left as text.",
    "dz.piUnknownType": "`{p}` matches no type in this engine, in {n} columns. They were left as text: {c}.",
    "dz.piEnum1": "{c}: the `{e}` enum became text with a check that accepts the same values.",
    "dz.piEnum": "The `{e}` enum became text in {n} columns, with a check that accepts the same values: {c}.",
    "dz.piCalcStored1": "{c}: the file does not say whether the computed column is stored. On PostgreSQL that is the only option.",
    "dz.piCalcStored": "The file does not say whether the computed column is stored, in {n} columns. On PostgreSQL that is the only option: {c}.",
    "dz.piUpdatedAt1": "{c}: `@updatedAt` is kept by Prisma on write, not by the database. It has no equivalent here.",
    "dz.piUpdatedAt": "{n} columns with `@updatedAt`: Prisma keeps it on write, not the database, so it has no equivalent here ({c}).",
    "dz.piView1": "`{c}` is a Prisma view. It came in as a table: the designer does not model views.",
    "dz.piView": "{n} Prisma views came in as tables: the designer does not model views ({c}).",
    "dz.piTypeBlock1": "`{c}` is an embedded `type`, from Mongo. It has no equivalent in a relational database.",
    "dz.piTypeBlock": "{n} embedded `type` blocks, from Mongo. They have no equivalent in a relational database ({c}).",
    "dz.piIgnored1": "`{c}` is marked `@@ignore` in Prisma. It came in anyway.",
    "dz.piIgnored": "{n} models marked `@@ignore` in Prisma. They came in anyway ({c}).",
    "dz.piAndMore": " and {m} more",
    "dz.piManyToMany": "{a} and {b} are many-to-many. Prisma does not write the join table, so `{t}` was created.",
    "dz.saveModelHint": "Writes the model to an .xml",
    "dz.exportSqlHint": "The script that creates the whole model",
    "dz.exportPrismaHint": "The matching schema.prisma",
    "dz.ixAsc": "Ascending — click to make it descend",
    "dz.ixDesc": "Descending — click to make it ascend",
    "dz.ixInclude": "Carries",
    "dz.ixIncludeHint": "Columns the index carries along without indexing them (INCLUDE)",
    "dz.ixWhere": "Only if",
    "dz.ixWhereHint": "The index condition: it only covers the rows that meet it",
    "dz.ixWherePh": "active = 1",
    "opt.ixExtras": "Indexes: ignore INCLUDE, WHERE and DESC",
    "opt.ixExtrasHelp": "Compares indexes by their columns and uniqueness only. Useful with an older model that does not carry that detail yet: without this, the script would recreate the index without it.",
    "inf.col": "Column",
    "inf.type": "Type",
    "inf.nulls": "Nulls",
    "inf.default": "Default",
    "inf.key": "Key",
    "inf.def": "Definition",
    "inf.indexes": "Indexes",
    "inf.checks": "Checks",
    "inf.rels": "Relationships",
    "inf.unique": "unique",
    "inf.domain": "domain",
    "inf.auto": "auto",
    "inf.pointsTo": "points to",
    "inf.receives": "referenced by",
    "inf.engine": "Engine",
    "inf.view": "View",
    "inf.viewLogical": "logical",
    "inf.viewPhysical": "physical",
    "inf.tables": "tables",
    "inf.columns": "columns",
    "inf.relations": "relationships",
    "inf.indexN": "indexes",
    "inf.diagram": "Diagram",
    "inf.hTables": "Tables",
    "inf.hOutside": "Relationships outside the area",
    "inf.outsideNote": "One end is inside and the other outside, so they are not in the diagram.",
    "inf.hDomains": "Domains",
    "inf.name": "Name",
    "inf.footer": "Generated by Schemir.",
    "inf.all": "Whole model",
    "inf.areaWarn": "<b>This report documents only the \u00ab{area}\u00bb area</b>, not the whole model: it covers {n} of {total} tables. The diagram and the lists below are for that area.",
    "dz.infEmpty": "Nothing to document: the model is empty.",
    "dz.infSave": "Save the report",
    "dz.infDone": "Report saved",
    "dz.infFail": "Could not save the report.",
    "dz.exportInf": "Model report (HTML)",
    "dz.exportInfHint": "A document with the tables, their columns, their relationships and the diagram inside",
    "dz.exportSvg": "Export diagram (SVG)",
    "dz.exportSvgHint": "A picture of what you see, for a document",
    "dz.svgSave": "Save the diagram",
    "dz.svgDone": "Diagram saved",
    "dz.svgFail": "Could not save the diagram.",
    "dz.svgEmpty": "There is no diagram to export: no tables are showing.",
    "dz.ejSeguridad": "Security (users and permissions)",
    "dz.ejSeguridadHint": "User, role and permission, with their two join tables",
    "dz.ejVentas": "Sales",
    "dz.ejVentasHint": "Customer, order, line and product",
    "dz.ejContenido": "Content",
    "dz.ejContenidoHint": "Author, article and tags",
    "dz.ejLoad": "Loads an example model. The one you have open is lost. Continue?",
    "dz.emptyNoModel": "No tables yet: export once you have one",
    "dz.verb": "Phrase from parent to child",
    "dz.verbInv": "Phrase from child to parent",
    "dz.verbPh": "contains",
    "dz.verbInvPh": "belongs to",
    "dz.issues": "Issues",
    "dz.stError1": "1 error",
    "dz.stErrors": "{n} errors",
    "dz.stWarn1": "1 warning",
    "dz.stWarns": "{n} warnings",
    "dz.issuesErr": "Errors",
    "dz.issuesWarn": "Warnings",
    "dz.vTableNoName": "A table with no name",
    "dz.vTableDup": "{t}: another table has this name",
    "dz.vTableNoCols": "{t}: no columns",
    "dz.vTableNoPk": "{t}: no primary key",
    "dz.vColNoName": "{t}: a column with no name",
    "dz.vColDup": "{q}: the column is there twice",
    "dz.vColNoType": "{q}: no type",
    "dz.vTypeUnknown": "{q}: \u201c{x}\u201d is not a {m} type",
    "dz.vTypeOld": "{q}: {x} is discouraged; use {y}",
    "dz.vTypeTooNew": "{q}: {x} needs {r} and the target is {v}",
    "dz.vArgNeeded": "{q}: {x} needs a length",
    "dz.vArgNotNum": "{q}: \u201c{a}\u201d is not a length",
    "dz.vArgMax": "{q}: {x} takes up to {n}, not {a}",
    "dz.vScale": "{q}: scale {b} exceeds precision {a}",
    "dz.vArgNone": "{q}: {x} takes no parentheses",
    "dz.vArg1": "{q}: {x} takes a single figure",
    "dz.vRelLost": "{n}: one of its two tables is missing",
    "dz.vRelNoCol": "{n}: {t} no longer has the column {c}",
    "dz.vRelType": "{n}: {c} is {x} and {pc} is {px}",
    "dz.vRelAuto": "{n}: {c} is inherited by the relationship and also generated by the engine",
    "dz.vRelNoKey": "{n}: {t} has no primary key to point at",
    "dz.vRelKey": "{n}: it must point at the whole key of {t} ({k})",
    "dz.vDomType": "{d}: \u201c{x}\u201d is not a {m} type",
    "dz.area": "Area",
    "dz.areaAll": "Whole model",
    "dz.areas": "Subject areas",
    "dz.areaNew": "New subject area",
    "dz.areaTitle": "Subject area",
    "dz.areaName": "Area name",
    "dz.areaDup": "There is already an area with that name",
    "dz.areaDel": "Delete the area {t}? The tables are not touched.",
    "dz.areaMembers": "Tables in the area",
    "dz.areaFilter": "Filter\u2026",
    "dz.areaRelated": "+ The related ones",
    "dz.areaRelatedHint": "Adds the tables that have a relationship with any of the ticked ones.",
    "dz.areaEmpty": "This area has no tables yet.",
    "dz.areaOut1": "1 relationship leaves the area",
    "dz.areaOut": "{n} relationships leave the area",
    "dz.areaRemove": "Remove from the area",
    "dz.areaNone": "no areas",
    "dz.naming": "Naming",
    "dz.nmTitle": "Physical names from the logical ones",
    "dz.nmCase": "Shape",
    "dz.nmMax": "Maximum length",
    "dz.nmMaxNone": "no limit",
    "dz.nmWords": "Glossary",
    "dz.nmWordsHint": "One word per row. With no abbreviation, the word is dropped from the name.",
    "dz.nmFrom": "Word",
    "dz.nmTo": "Abbreviation",
    "dz.nmDrop": "(dropped)",
    "dz.nmAdd": "+ Word",
    "dz.nmScope": "Apply to",
    "dz.nmTables": "Tables",
    "dz.nmCols": "Columns",
    "dz.nmPreview": "What will change",
    "dz.nmNone": "Nothing to change. Physical names are derived from the logical ones, and none here derives into something different.",
    "dz.nmClash": "clashes with another",
    "dz.nmApply": "Apply",
    "dz.nmSave": "Save rules",
    "dz.nmCount": "{n} changes",
    "dz.nmCount1": "1 change",
    "dz.nmWordDel": "Remove {t} from the glossary?",
    "dz.indexes": "Indexes",
    "dz.ixAdd": "+ Index",
    "dz.ixName": "Index name",
    "dz.ixUnique": "unique",
    "dz.ixCol": "+ column",
    "dz.ixNone": "No indexes.",
    "dz.ixDel": "Remove the index",
    "dz.ixDelCol": "Remove the column from the index",
    "dz.thDefault": "default",
    "dz.thNote": "definition",
    "dz.tableNote": "Table definition",
    "dz.noteHint": "What this table is and what it is for",
    "dz.noteCol": "What this column holds",
    "dz.vNoteLong": "{x}: the definition is over {n} characters and MySQL truncates it on create",
    "dz.defEg": "0, 'A', GETDATE()",
    "dz.defHint": "The value the engine writes when the row arrives without this field. Written exactly as it goes into the SQL.",
    "dz.defAuto": "The value comes from the column's generator.",
    "dz.defDomain": "The default value belongs to the domain.",
    "dz.checks": "Checks",
    "dz.chkAdd": "+ Check",
    "dz.chkExpr": "The condition every row has to meet",
    "dz.chkNone": "No checks.",
    "dz.chkDel": "Remove the check",
    "dz.vIxEmpty": "{t}: index {x} has no columns",
    "dz.vIxDup": "{t}: there are two indexes called {x}",
    "dz.vIxCol": "{t}: index {x} names {c}, which does not exist",
    "dz.vIxPk": "{t}: index {x} repeats the primary key, which already has one",
    "dz.vFkNoIx": "{n}: the foreign key on {t} has no index",
    "dz.vChkEmpty": "{x}: the check says nothing",
    "dz.vChkDup": "{x}: there is another check with this name",
    "dz.vChkCol": "{x}: it names no column of {t}",
    "dz.vCalcEmpty": "{q}: it is computed and has no expression",
    "dz.vCalcCol": "{q}: its expression names no other column of the table",
    "dz.vCalcSelf": "{q}: its expression names itself",
    "dz.vCalcPk": "{q}: a computed column in the primary key must be stored",
    "dz.vChkMy": "{t}: MySQL enforces checks from 8.0.16 and MariaDB from 10.2.1; before that it accepts them and does not apply them",
    "dz.vDefAuto": "{q}: it has a default value and the engine also generates it",
    "dz.vAutoMany": "{t}: {n} columns are generated by the engine and {x} allows only {m} per table",
    "dz.vAutoKey": "{t}: {c} is generated by the engine, and {x} needs it to lead an index or the primary key",
    "dz.vAutoPk": "{t}: {c} is generated by the engine, and {x} only fits on the primary key, on its own",
    "dz.vDefQuote": "{q}: “{x}” is text without quotes",
    "dz.domains": "Domains",
    "dz.domainNew": "New domain",
    "dz.domainTitle": "Domain",
    "dz.domainCheck": "rule (CHECK)",
    "dz.domainCheckHint": "In here the column is called VALUE; on generating it becomes its name.",
    "dz.domainNote": "definition",
    "dz.domainNotePh": "What this domain is for",
    "dz.vDomNoValue": "Domain \u00ab{d}\u00bb has a rule that does not mention VALUE: it will be written the same on every column that uses it.",
    "inf.rule": "Rule",
    "dz.domainName": "Domain name",
    "dz.domainAdd": "New domain",
    "dz.domainUsed": "{n} columns use it",
    "dz.domainUsed1": "1 column uses it",
    "dz.domainFree": "no column uses it",
    "dz.domainDel": "{t}: removing it leaves its columns with the type they have now. Continue?",
    "dz.domainDup": "There is already a domain with that name.",
    "dz.viewLogical": "Logical",
    "dz.viewPhysical": "Physical",
    "dz.viewLogicalHint": "Logical view: business names, no engine types",
    "dz.logicalName": "Logical name",
    "dz.logicalCol": "logical",
    "dz.sameAsPhysical": "same as physical",
    "dz.color": "Colour",
    "dz.cNone": "no colour",
    "dz.cBlue": "blue",
    "dz.cCyan": "cyan",
    "dz.cGreen": "green",
    "dz.cAmber": "amber",
    "dz.cRed": "red",
    "dz.cViolet": "violet",
    "dz.cGray": "grey",
    "dz.toolSelect": "Select \u00b7 drag the canvas to move around, Shift for a marquee",
    "dz.toolTable": "New table · click on the canvas",
    "dz.toolIdent": "Identifying relationship · the key joins the child’s primary key",
    "dz.toolNoIdent": "Non-identifying relationship · the key stays out of the primary key",
    "dz.toolM2M": "Many to many · creates the bridge table",
    "dz.toolHint": "Drag from parent to child",
    "dz.relType": "Relationship type",
    "dz.typeIdent": "identifying (the key joins the primary key)",
    "dz.typeNoIdent": "non-identifying (the key stays out)",
    "dz.bridgeMade": "{t}: bridge table created with both keys.",
    "dz.treeTables": "Tables",
    "dz.treeRels": "Relations",
    "dz.treeSchemas": "Schemas",
    "dz.treeEmpty": "The model is empty.",
    "dz.stCols": "{n} columns",
    "dz.stCol1": "1 column",
    "dz.stRels": "{n} relations",
    "dz.stRel1": "1 relation",
    "dz.stTables": "{n} tables",
    "dz.stTable1": "1 table",
    "dz.addRel": "Add relation",
    "dz.addCol": "column",
    "dz.colName": "name",
    "dz.colType": "type",
    "dz.thAuto": "auto value",
    "dz.delTable": "Delete table",
    "dz.save": "Save",
    "dz.sqlTitle": "Model SQL",
    "dz.prismaTitle": "Prisma schema",
    "dz.schema": "Schema",
    "dz.tableTitle": "Table",
    "dz.tabCols": "Columns",
    "dz.tableName": "Table name",
    "dz.editCols": "Edit columns",
    "dz.editHint": "Double-click to edit the columns",
    "dz.close": "Close",
    "dz.up": "Move up",
    "dz.down": "Move down",
    "dz.delCol": "Remove the column",
    "dz.noCols": "No columns yet.",
    "dz.autoId": "counter kept by the engine",
    "dz.autoUuid": "unique id generated by the engine",
    "dz.autoHint": "Value the engine sets when the row is inserted",
    "dz.autoCalc": "The engine computes it from other columns of the row",
    "dz.autoCalcL": "computed",
    "dz.autoCalcStoredL": "computed · stored",
    "dz.calcEg": "price * quantity",
    "dz.calcHint": "Expression the value comes from. It is not interpreted: it goes into the SQL as written",
    "inf.calc": "computed",
    "dz.move": "Drag to move the table",
    "dz.resize": "Drag to resize · double-click for its natural size",
    "dz.openModel": "Open model",
    "dz.saveModel": "Save model",
    "dz.openConfirm": "Open the model from the file? It replaces the one on screen.",
    "dz.badXml": "The file is not valid XML.",
    "dz.notModel": "The file is not a Schemir model (no schemir-model element).",
    "dz.emptyModel": "The model in the file has no tables.",
    "dz.newSchema": "+ new schema\u2026",
    "dz.newSchemaTitle": "New schema",
    "dz.schemaName": "Schema name",
    "dz.schemaOf": "Schema the table belongs to",
    "dz.version": "Target version",
    "dz.versionNeeds": "This model runs on {m} {r} or newer.",
    "dz.versionTooOld": "You picked {m} {v}, but the model needs {r} or newer.",
    "dz.needsVersion": "{x} exists since {v}, newer than the version you picked.",
    "dz.deprecated": "Deprecated: use {x}.",
    "dz.overMax": "The engine allows up to {n}.",
    "dz.typeOther": "other\u2026",
    "dz.length": "len.",
    "dz.precision": "prec.",
    "dz.scale": "scale",
    "dz.maxHint": "No length limit: varchar(max)",
    "dz.dragHint": "Drag from this key onto the table that inherits it",
    "dz.relTitle": "Relation (foreign key)",
    "dz.relName": "Relation name",
    "dz.relMigrate": "{p} migrates to {t} as",
    "dz.onDelete": "On parent delete",
    "dz.onUpdate": "On parent update",
    "dz.relEdit": "Click to change it",
    "dz.relHint": "Drag from the parent key’s dot onto the child table: the whole key migrates, composite or not.",
    "dz.noRels": "No relations yet.",
    "dz.cat.number": "Numbers",
    "dz.cat.text": "Text",
    "dz.cat.date_time": "Date and time",
    "dz.cat.binary": "Binary",
    "dz.cat.boolean": "Boolean",
    "dz.cat.other": "Other",
    "btn.ok": "OK",
    "btn.cancel": "Cancel",
    "banner.noBackend": "⚠️ This UI needs the backend. Run it with cargo run or npm run tauri dev.",
    "card.origin": "Source",
    "card.dest": "Target",
    "field.server": "Server",
    "field.port": "Port",
    "field.database": "Database",
    "field.user": "User",
    "field.password": "Password",
    "field.winAuth": "Windows authentication",
    "field.trustCert": "Trust any server certificate",
    "field.caFile": "CA certificate (PEM)",
    "ph.caFile": "C:\\certs\\company-ca.pem",
    "aria.whatIsThis": "What does this mean?",
    "hint.tls": "Unticked, Schemir checks that the certificate is signed by a trusted authority and that the name is the server you called. Tick it only for a server with a self-signed certificate —normal on a freshly installed SQL Server— knowing what it means: it will still encrypt, but it no longer checks who it is talking to. For a company CA of your own, the file below is better.",
    "hint.sqlserver": "With the default port, Schemir connects the way SSMS does (shared memory or named pipes when the server is local). Set another port only to force TCP.",
    "field.sqliteFile": "SQLite file",
    "ph.database": "sales",
    "ph.sqlitePath": "/path/to/db.db",
    "hint.sqlite": "Pick the .db / .sqlite file with “Browse…” or paste the path.",
    "hint.mysql": "In MySQL / MariaDB the schema IS the database: the one you type here is what gets compared.",
    "btn.browse": "Browse…",
    "btn.test": "Test connection",
    "conn.recent": "Recent…",
    "conn.recentTitle": "Recent connections (no password)",
    "btn.compare": "Compare objects",
    "btn.comparing": "Comparing…",
    "btn.comparingS": "Comparing… {s} s",
    "compare.working": "Reading the catalogue of both databases. On large schemas this can take several minutes.",
    "btn.copy": "Copy",
    "btn.copied": "Copied!",
    "btn.saveSql": "Save .sql",
    "status.testing": "Testing…",
    "compare.hint": "Test both A and B connections to enable the comparison.",
    "cmp.open": "Open comparison…",
    "cmp.save": "Save comparison",
    "cmp.loaded": "✓ Comparison loaded. Reconnect (passwords) and compare.",
    "cmp.invalid": "The file is not a valid Schemir comparison.",
    "opt.title": "Comparison options",
    "opt.ignore": "Ignore",
    "opt.case": "Case",
    "opt.whitespace": "Whitespace",
    "opt.comments": "Comments",
    "opt.colDefault": "Column default value",
    "opt.compare": "Compare",
    "opt.tables": "Tables",
    "opt.views": "Views",
    "opt.procedures": "Procedures",
    "opt.functions": "Functions",
    "opt.indexes": "Indexes",
    "opt.fks": "Foreign keys",
    "opt.checks": "CHECK constraints",
    "opt.pks": "Primary keys",
    "opt.triggers": "Triggers",
    "opt.objects": "Sequences and types",
    "opt.grants": "Permissions",
    "opt.grantsHelp": "Off by default: development users and production users are not the same and should not be. Missing GRANTs are written; REVOKEs come out commented, because taking a permission away from someone locks them out of the database and that is not a generator’s call.",
    "opt.safety": "Safety",
    "opt.blockDataLoss": "Block on possible data loss",
    "opt.blockDataLossHelp":
      "Prepends a check that stops the script if the table has rows, before dropping a column or a table or changing a type.",
    "step.connection": "Connection",
    "step.comparison": "Comparison",
    "btn.back": "← Connection",
    "tab.diff": "Differences",
    "tab.script": "Synchronization script",
    "tab.data": "Row data",
    "tab.diagram": "Diagram",
    "data.table": "Table",
    "btn.compareData": "Compare data",
    "data.comparing": "Comparing…",
    "data.comparingS": "Comparing… {s} s",
    "data.working": "Reading the rows of both tables…",
    "data.leftRows": "Rows only in the source",
    "data.rightRows": "Rows only in the target",
    "data.diffRows": "Rows different",
    "data.equalRows": "Rows equal",
    "data.opInsert": "New",
    "data.opUpdate": "Changed",
    "data.opDelete": "Extra",
    "data.gridMore": "Showing {0} of {1} differing rows (full DML below).",
    "data.wasLabel": "was",
    "data.info": "DML to make B's data match A · review it before running.",
    "data.none": "-- No data differences.",
    "data.cut": "The script is cut short: there are {n} differences and only the first ones fit. Applying it leaves B half done \u2014 compare again afterwards to generate the rest.",
    "data.paged": "Large table: it was compared by reading it in passes. The counts and the script are the same; the only thing that cannot be shown here is the previous values of the rows that changed.",
    "data.noTables": "No tables in both databases.",
    "data.hint": "Pick a table and click “Compare data”.",
    "search.ph": "Search object…",
    "empty.filter": "No objects match the filter.",
    "script.info": "SQL to make <b class=\"side-b-text\">B</b> match <b class=\"side-a-text\">A</b> · review it before running.",
    "script.none": "-- (no changes)",
    "btn.apply": "Apply to B",
    "apply.confirm": "Apply the script to the target database? This MODIFIES it (creates, alters and drops objects). Make a backup first.",
    "apply.applying": "Applying…",
    "apply.done": "✓ Applied to B. Compare again to confirm.",
    "diagram.legend": "Entity-relationship diagram · 🔑 PK · 🔗 FK",
    "diagram.sideDiff": "Differences",
    "diagram.sideA": "Source",
    "diagram.sideB": "Target",
    "diagram.empty": "No tables to diagram on this side.",
    "diagram.noEngine": "Could not load the diagram engine.",
    "zoom.in": "Zoom in",
    "zoom.out": "Zoom out",
    "zoom.fit": "Reset view",
    "zoom.full": "Fullscreen",
    "btn.exportPng": "Export PNG",
    "btn.exportSvg": "Export SVG",
    "export.png": "Save the diagram as a PNG image",
    "export.svg": "Save the diagram as SVG (vector)",
    "btn.report": "Export report",
    "report.hint": "Save an HTML report (printable to PDF)",
    "report.title": "Comparison report",
    "report.generated": "Generated",
    "report.objects": "Objects with differences",
    "report.script": "Synchronization script",
    "report.noChanges": "No differences found.",
    "sel.syncAll": "Sync all",
    "sel.count": "{0} of {1} objects",
    "sel.include": "Include in synchronization",
    "script.noneSel": "(no objects selected to synchronize)",
    "apply.nothing": "No objects selected to apply.",
    "diag.field": "Field",
    "diag.type": "Data type",
    "diag.key": "Key",
    "detail.field": "Field",
    "detail.a": "Source",
    "detail.b": "Target",
    "status.only_in_left": "Only in the source",
    "status.only_in_right": "Only in the target",
    "status.different": "Different",
    "status.equal": "Equal",
    "type.table": "Table",
    "type.view": "View",
    "type.procedure": "Procedure",
    "type.function": "Function",
    "type.primary_key": "Primary key",
    "type.index": "Index",
    "type.foreign_key": "Foreign key",
    "type.check": "Constraint",
    "type.trigger": "Trigger",
    "type.unique": "UNIQUE constraint",
    "type.sequence": "Sequence",
    "type.user_type": "Type",
    "type.grant": "Permission",
    "err.noBackend": "No backend: open the app with cargo run or npm run tauri dev (a plain browser has no database connection).",
    "err.needDatabase": "Pick the database: without it the connection lands in whatever the server defaults to, which is almost never the one you meant to compare.",
    "status.pickDb": "Connected to the server · {n} databases available: pick one under “Database”.",
    "status.noDbs": "Connected to the server, but there is no database you can open.",
    "status.nDbs": "{n} databases",
    "db.connectFirst": "Connect to the server to list databases",
    "db.pick": "— pick a database —",
    "err.needPath": "Pick the SQLite file.",
  },
};

let lang = (() => {
  // 1) Preferencia guardada por el usuario (selector de idioma).
  try {
    const saved = localStorage.getItem("schemir.lang");
    if (saved) return saved;
  } catch {}
  // 2) Sin preferencia: autodetecta el idioma del sistema. Español → "es";
  //    cualquier otro → "en". Alcance internacional sin perder a los
  //    usuarios hispanohablantes.
  try {
    return (navigator.language || "en").toLowerCase().startsWith("es") ? "es" : "en";
  } catch {
    return "en";
  }
})();

/** Traduce una clave al idioma actual (con respaldo a ES y luego a la clave). */
function t(key) {
  return (I18N[lang] && I18N[lang][key]) || I18N.es[key] || key;
}

/** Aplica el idioma a todo el DOM y re-renderiza lo dinámico. */
function applyI18n() {
  document.documentElement.lang = lang;
  document.querySelectorAll("[data-i18n]").forEach((el) => (el.textContent = t(el.dataset.i18n)));
  document.querySelectorAll("[data-i18n-html]").forEach((el) => (el.innerHTML = t(el.dataset.i18nHtml)));
  document.querySelectorAll("[data-i18n-ph]").forEach((el) => (el.placeholder = t(el.dataset.i18nPh)));
  document.querySelectorAll("[data-i18n-title]").forEach((el) => (el.title = t(el.dataset.i18nTitle)));
  // El globo del icono de informacion lleva su texto en un atributo, pero sale
  // del mismo diccionario que todo lo demas y por eso sigue cambiando de idioma.
  document.querySelectorAll("[data-tip]").forEach((el) => el.setAttribute("data-texto", t(el.dataset.tip)));
  document.querySelectorAll("[data-i18n-aria]").forEach((el) => el.setAttribute("aria-label", t(el.dataset.i18nAria)));
  const chip = document.getElementById("chip-ver");
  if (chip) chip.textContent = "v0.2 · " + t("app.tagline");
  document.querySelectorAll(".lang-toggle button").forEach((b) => b.classList.toggle("active", b.dataset.lang === lang));
  if (compareBtn) compareBtn.textContent = comparing ? t("btn.comparing") : t("btn.compare");
  renderRecentSelectors();

  // Re-render de lo generado por JS.
  const results = document.getElementById("results");
  if (results && !results.hidden) {
    renderResults();
    updateScriptFromSelection();
    if (!document.getElementById("tab-diagram").hidden) renderDiagram();
  }
  const designer = document.getElementById("designer");
  if (designer && !designer.hidden) renderDesigner();
}

// ===========================================================================
// Puente con Tauri
// ===========================================================================
async function invoke(cmd, args) {
  const tauri = window.__TAURI__;
  if (!tauri?.core?.invoke) throw new Error(t("err.noBackend"));
  return tauri.core.invoke(cmd, args);
}

async function pickSqliteFile() {
  const tauri = window.__TAURI__;
  const options = {
    multiple: false,
    directory: false,
    title: t("field.sqliteFile"),
    filters: [
      { name: "SQLite", extensions: ["db", "sqlite", "sqlite3", "db3"] },
      { name: "*", extensions: ["*"] },
    ],
  };
  let sel = tauri?.dialog?.open ? await tauri.dialog.open(options) : await invoke("plugin:dialog|open", { options });
  if (Array.isArray(sel)) sel = sel[0];
  if (sel && typeof sel === "object") sel = sel.path ?? null;
  return sel || null;
}

async function saveSqlDialog() {
  const tauri = window.__TAURI__;
  const options = { title: t("btn.saveSql"), defaultPath: "sincronizacion.sql", filters: [{ name: "SQL", extensions: ["sql"] }] };
  let p = tauri?.dialog?.save ? await tauri.dialog.save(options) : await invoke("plugin:dialog|save", { options });
  if (p && typeof p === "object") p = p.path ?? null;
  return p || null;
}

/** Diálogo "Guardar como…" genérico (lo usan las exportaciones del diagrama). */
async function saveFileDialog(title, defaultPath, filterName, ext) {
  const tauri = window.__TAURI__;
  const options = { title, defaultPath, filters: [{ name: filterName, extensions: [ext] }] };
  let p = tauri?.dialog?.save ? await tauri.dialog.save(options) : await invoke("plugin:dialog|save", { options });
  if (p && typeof p === "object") p = p.path ?? null;
  return p || null;
}

// ===========================================================================
// Iconos y metadatos (independientes del idioma)
// ===========================================================================
const ICON = {
  table: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 10h18M9 4v16"/></svg>',
  view: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/></svg>',
  procedure: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="m7 9 3 3-3 3M13 15h4"/></svg>',
  function: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M8 4c-2 0-3 1-3 3v2c0 1-1 1.6-2 1.6 1 0 2 .6 2 1.6v2c0 2 1 3 3 3M16 4c2 0 3 1 3 3v2c0 1 1 1.6 2 1.6-1 0-2 .6-2 1.6v2c0 2-1 3-3 3"/></svg>',
  index: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M4 6h16M4 12h16M4 18h9"/></svg>',
  primary_key: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="8" cy="15" r="4"/><path d="m10.6 12.4 7.4-7.4M15 8l2 2 2-2"/></svg>',
  foreign_key: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M10 13a5 5 0 0 0 7 0l2-2a5 5 0 0 0-7-7l-1 1"/><path d="M14 11a5 5 0 0 0-7 0l-2 2a5 5 0 0 0 7 7l1-1"/></svg>',
  check: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M12 3 5 6v6c0 4 3 7 7 9 4-2 7-5 7-9V6l-7-3Z"/><path d="m9 12 2 2 4-4"/></svg>',
  trigger: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M13 2 4 14h7l-1 8 9-12h-7l1-8Z"/></svg>',
  unique: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M4 6h16M4 12h16M4 18h9"/><circle cx="18" cy="18" r="3"/></svg>',
  sequence: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><path d="M5 7h3M5 12h3M5 17h3M12 7h7M12 12h7M12 17h7"/></svg>',
  user_type: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M4 7V5h16v2M12 5v14M9 19h6"/></svg>',
  grant: '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><circle cx="9" cy="8" r="3.2"/><path d="M3 20c0-3.3 2.7-5 6-5 1.3 0 2.5.3 3.5.8M16 15l2 2 4-4"/></svg>',
};

// El backend manda el tipo en español; lo mapeamos a una clave estable.
const TYPE_KEY = {
  "Tabla": "table",
  "Vista": "view",
  "Procedimiento": "procedure",
  "Función": "function",
  "Índice": "index",
  "Clave primaria": "primary_key",
  "Clave foránea": "foreign_key",
  "Restricción": "check",
  "Disparador": "trigger",
  // «Restricción» a secas es la de CHECK, que ya estaba. Una UNIQUE lleva su
  // palabra para que no compartan icono: en la lista se sueltan distinto y
  // llamarlas igual haría pensar que no.
  "Restricción UNIQUE": "unique",
  "Secuencia": "sequence",
  "Tipo": "user_type",
  "Permiso": "grant",
};
const typeKey = (ot) => TYPE_KEY[ot] || "table";
const objIcon = (ot) => ICON[typeKey(ot)] || ICON.table;
const typeLabel = (ot) => t("type." + typeKey(ot));

const STATUS = {
  only_in_left: { badge: "left", stat: "left" },
  only_in_right: { badge: "right", stat: "right" },
  different: { badge: "diff", stat: "diff" },
  equal: { badge: "equal", stat: "equal" },
};

// Estado de la vista.
let lastObjects = [];
let lastScript = "";
let lastDataDml = "";            // DML de la última comparación de datos
let lastUnits = [];              // unidades del script (una por objeto)
let unitKeys = new Set();        // claves (tipo + nombre) que tienen SQL
let deselected = new Set();      // objetos desmarcados (excluidos del script)
const unitKey = (ot, name) => ot + "\u0000" + name;
let lastDiagramA = { tables: [], relations: [] };
let lastDiagramB = { tables: [], relations: [] };
let lastDiagramDiff = { tables: [], relations: [] };
let diaSide = "diff";
let comparing = false;
const activeFilters = new Set(["only_in_left", "only_in_right", "different"]);
let searchText = "";

// Opciones de comparación (persistidas); los nombres coinciden con Rust CompareOptions.
const DEFAULT_OPTIONS = {
  ignore_case: true, ignore_whitespace: true, ignore_comments: false, ignore_column_default: false,
  block_on_data_loss: true,
  // Apagada: el disenador ya sabe decir las tres cosas, asi que lo normal es
  // mirarlas. Se enciende a mano para un modelo de antes de que supiera.
  ignore_index_extras: false,
  tables: true, views: true, procedures: true, functions: true, indexes: true, foreign_keys: true, checks: true, primary_keys: true, triggers: true,
  // Secuencias y tipos, encendidos como los demas: son objetos del esquema y
  // quien compara dos esquemas los quiere ver.
  objects: true,
  // Los permisos NO. Quien compara dos bases para igualarlas casi nunca quiere
  // igualar tambien quien puede entrar en ellas: los usuarios de desarrollo y
  // los de produccion no son los mismos y no deben serlo. Encendido de serie
  // llenaria el informe de diferencias que nadie va a arreglar.
  grants: false,
};
let compareOptions = (() => {
  try {
    return { ...DEFAULT_OPTIONS, ...JSON.parse(localStorage.getItem("schemir.options") || "{}") };
  } catch {
    return { ...DEFAULT_OPTIONS };
  }
})();

/** Refleja las opciones guardadas en las casillas y las persiste al cambiarlas. */
function setupOptions() {
  document.querySelectorAll("#cmp-options input[data-opt]").forEach((cb) => {
    cb.checked = !!compareOptions[cb.dataset.opt];
    cb.addEventListener("change", () => {
      compareOptions[cb.dataset.opt] = cb.checked;
      try {
        localStorage.setItem("schemir.options", JSON.stringify(compareOptions));
      } catch {}
    });
  });
}

// ===========================================================================
// Selector de motor por tarjeta
// ===========================================================================

/** Puerto que escucha cada motor cuando se instala sin tocar nada. */
const DEFAULT_PORTS = { sqlserver: 1433, postgres: 5432, mysql: 3306 };

/** Nombre legible del motor (MySQL y MariaDB comparten lector y dialecto). */
function engineLabel(engine) {
  return { postgres: "PostgreSQL", sqlite: "SQLite", mysql: "MySQL / MariaDB" }[engine] || "SQL Server";
}

/** Puerto por defecto del motor, o el de SQL Server si no se reconoce. */
function defaultPort(engine) {
  return DEFAULT_PORTS[engine] || DEFAULT_PORTS.sqlserver;
}

/**
 * Deja la tarjeta con los campos que toca: SQL Server, PostgreSQL y MySQL
 * comparten los de servidor; SQLite usa el de archivo.
 */
function applyEngineFields(card, engine) {
  card.querySelector(".f-sqlserver").hidden = engine === "sqlite";
  card.querySelector(".f-sqlite").hidden = engine !== "sqlite";
  const mysqlHint = card.querySelector(".hint-mysql");
  if (mysqlHint) mysqlHint.hidden = engine !== "mysql";
  // La autenticación integrada es cosa de SQL Server.
  const winRow = card.querySelector(".winauth-row");
  if (winRow) winRow.hidden = engine !== "sqlserver";
  const ssHint = card.querySelector(".hint-sqlserver");
  if (ssHint) ssHint.hidden = engine !== "sqlserver";
  // Las bases listadas eran de otro servidor: el selector vuelve a empezar.
  setDbPicker(card, null);
  applyWinAuth(card);
}

/** Con autenticación de Windows no hay usuario ni contraseña que escribir. */
function applyWinAuth(card) {
  const cb = card.querySelector('input[name="windows_auth"]');
  const on = card.dataset.engine === "sqlserver" && !!cb?.checked;
  ["user", "password"].forEach((name) => {
    const el = card.querySelector(`input[name="${name}"]`);
    if (!el) return;
    el.disabled = on;
    el.closest("label")?.classList.toggle("off", on);
  });
}
document.querySelectorAll(".card").forEach((card) => {
  card.querySelectorAll(".seg").forEach((seg) => {
    seg.addEventListener("click", () => {
      const engine = seg.dataset.engine;
      card.dataset.engine = engine;
      card.querySelectorAll(".seg").forEach((s) => s.classList.toggle("active", s === seg));
      applyEngineFields(card, engine);
      // Puerto por defecto según el motor: solo se pisa si el que hay es el de
      // otro motor (o está vacío), nunca uno que haya escrito el usuario.
      const portInput = card.querySelector('input[name="port"]');
      const esPorDefecto = portInput && (portInput.value === "" || Object.values(DEFAULT_PORTS).some((p) => String(p) === portInput.value));
      if (esPorDefecto) portInput.value = String(defaultPort(engine));
    });
  });
  const winCb = card.querySelector('input[name="windows_auth"]');
  if (winCb) winCb.addEventListener("change", () => applyWinAuth(card));
  applyWinAuth(card);
  attachDbPicker(card);
});

function readConfig(side) {
  const card = document.querySelector(`.card[data-side="${side}"]`);
  const engine = card.dataset.engine;
  const val = (name) => card.querySelector(`input[name="${name}"]`)?.value.trim() ?? "";
  if (engine === "sqlite") {
    return { engine: "sqlite", path: val("path"), host: "", database: "", user: "", password: "", port: 0 };
  }
  return {
    engine,
    host: val("host") || "localhost",
    port: Number(val("port")) || defaultPort(engine),
    database: val("database"),
    user: val("user"),
    password: val("password"),
    // Solo SQL Server la entiende; en los otros motores viaja siempre en false.
    windows_auth: engine === "sqlserver" && !!card.querySelector('input[name="windows_auth"]')?.checked,
    // El certificado del servidor. La casilla dice «confiar en cualquiera», que
    // es lo que el usuario entiende, y aquí se traduce al modo que espera Rust:
    // sin tildar se VALIDA, que es lo de serie.
    tls: card.querySelector('input[name="trust_cert"]')?.checked ? "trust_server" : "verify",
    ca_file: val("ca_file"),
    path: "",
  };
}

/** Pone un desplegable de bases de datos junto al campo de texto.
 *
 * El campo de texto sigue siendo la fuente de la verdad (de ahí lo lee
 * `readConfig`); el desplegable solo escribe en él. Se ven uno u otro, nunca los
 * dos, según el estado en que esté la tarjeta. */
function attachDbPicker(card) {
  const input = card.querySelector('input[name="database"]');
  if (!input || card.querySelector("select.db-select")) return;
  const sel = document.createElement("select");
  sel.className = "db-select";
  input.after(sel);
  sel.addEventListener("change", () => {
    input.value = sel.value;
    // La base salió de la lista del propio servidor, así que elegirla ya deja
    // la conexión lista: no hace falta volver a probarla.
    connOk[card.dataset.side] = !!sel.value;
    refreshCompareState();
  });
  setDbPicker(card, null);
}

/** Estado del selector de base de datos.
 *
 *  · `null`  → todavía no se ha conectado.
 *  · `[]`    → conectado, pero el login no puede enumerar ninguna: se escribe.
 *  · lista   → conectado: se elige de ahí.
 */
function setDbPicker(card, bases) {
  const input = card.querySelector('input[name="database"]');
  const sel = card.querySelector("select.db-select");
  if (!input || !sel) return;

  const verTexto = () => { sel.hidden = true; input.hidden = false; };
  const verLista = () => { sel.hidden = false; input.hidden = true; };

  if (bases === null) {
    // Sin conectar: si ya hay un nombre (de una comparación guardada, por
    // ejemplo) se muestra tal cual; si no, el desplegable dice qué hacer.
    if (input.value) return verTexto();
    verLista();
    sel.disabled = true;
    sel.replaceChildren(new Option(t("db.connectFirst"), ""));
    return;
  }
  if (bases.length === 0) {
    return verTexto();
  }
  verLista();
  sel.disabled = false;
  sel.replaceChildren(new Option(t("db.pick"), ""), ...bases.map((b) => new Option(b, b)));
  sel.value = bases.includes(input.value) ? input.value : "";
  if (!sel.value) input.value = "";
}

/** Qué le falta a una conexión para poder usarse, o `null` si está completa.
 *
 * La base de datos es obligatoria a propósito: si se manda vacía, el servidor
 * acepta la conexión igual y te deja en la base por defecto del login (`master`,
 * casi siempre). Antes eso se reportaba como «Conexión OK» y parecía que todo
 * estaba bien cuando no se había elegido nada. */
function connError(c) {
  if (c.engine === "sqlite") return c.path ? null : t("err.needPath");
  return c.database ? null : t("err.needDatabase");
}

// ===========================================================================
// Conexiones recientes (se recuerdan localmente, SIN la contraseña)
// ===========================================================================
let recentConns = (() => {
  try {
    return JSON.parse(localStorage.getItem("schemir.recentConns") || "[]");
  } catch {
    return [];
  }
})();

/** Firma única de una conexión (para no repetir la misma en la lista). */
function connSig(c) {
  if (c.engine === "sqlite") return "sqlite|" + c.path;
  return `${c.engine}|${c.host}:${c.port}/${c.database}@${c.windows_auth ? "(windows)" : c.user}`;
}

/** Etiqueta corta y legible de una conexión. */
function connProfileLabel(c) {
  if (c.engine === "sqlite") return "SQLite · " + (String(c.path).split(/[\\/]/).pop() || "—");
  return engineLabel(c.engine) + " · " + (c.database || c.host || "—");
}

/** Guarda una conexión válida en la lista de recientes (sin contraseña). */
function rememberConn(c) {
  if (!c) return;
  const useful = c.engine === "sqlite" ? !!c.path : !!(c.host || c.database);
  if (!useful) return;
  const profile = { engine: c.engine, host: c.host, port: c.port, database: c.database, user: c.user, path: c.path, windows_auth: !!c.windows_auth, tls: c.tls, ca_file: c.ca_file };
  const sig = connSig(c);
  recentConns = [profile, ...recentConns.filter((p) => connSig(p) !== sig)].slice(0, 8);
  try {
    localStorage.setItem("schemir.recentConns", JSON.stringify(recentConns));
  } catch {}
  renderRecentSelectors();
}

/** Rellena el selector «Recientes…» de cada tarjeta (oculto si no hay ninguna). */
function renderRecentSelectors() {
  document.querySelectorAll(".card-foot .recent-select").forEach((sel) => {
    const has = recentConns.length > 0;
    sel.hidden = !has;
    if (!has) return;
    sel.innerHTML =
      `<option value="">${esc(t("conn.recent"))}</option>` +
      recentConns.map((p, i) => `<option value="${i}">${esc(connProfileLabel(p))}</option>`).join("");
    sel.value = "";
    sel.title = t("conn.recentTitle");
  });
}

/** Aplica una conexión guardada a una tarjeta (deja la contraseña vacía). */
function applyConnProfile(card, p) {
  if (!p) return;
  const engine = p.engine || "sqlserver";
  card.dataset.engine = engine;
  card.querySelectorAll(".seg").forEach((s) => s.classList.toggle("active", s.dataset.engine === engine));
  applyEngineFields(card, engine);
  const set = (name, val) => {
    const el = card.querySelector(`input[name="${name}"]`);
    if (el) el.value = val ?? "";
  };
  if (engine === "sqlite") {
    set("path", p.path);
  } else {
    set("host", p.host);
    set("port", p.port || defaultPort(engine));
    set("database", p.database);
    set("user", p.user);
    const winCb = card.querySelector('input[name="windows_auth"]');
    if (winCb) winCb.checked = !!p.windows_auth;
    const tlsCb = card.querySelector('input[name="trust_cert"]');
    // Un perfil guardado antes de que esto existiera no trae `tls`, y entonces
    // la casilla queda sin tildar: se valida. Es lo correcto aunque haga fallar
    // una conexión que hasta ayer funcionaba; el error dice qué tildar.
    if (tlsCb) tlsCb.checked = p.tls === "trust_server";
    const caIn = card.querySelector('input[name="ca_file"]');
    if (caIn) caIn.value = p.ca_file || "";
    applyWinAuth(card);
    // El perfil trae un nombre de base, pero todavía no se ha conectado: hay
    // que devolver el selector a su estado inicial para que ese nombre se VEA
    // (si no, quedaría escondido detrás del desplegable).
    setDbPicker(card, null);
  }
  set("password", ""); // nunca guardamos ni rellenamos contraseñas
  // La conexión queda por validar: hay que volver a probarla.
  const side = card.dataset.side;
  connOk[side] = false;
  const status = card.querySelector(".conn-status");
  if (status) {
    status.className = "conn-status";
    status.textContent = "";
  }
  refreshCompareState();
}

// ===========================================================================
// Guardar / abrir una comparación completa (conexiones + opciones, sin claves)
// ===========================================================================
async function pickFile(title, filters) {
  const tauri = window.__TAURI__;
  const options = { multiple: false, directory: false, title, filters };
  let sel = tauri?.dialog?.open ? await tauri.dialog.open(options) : await invoke("plugin:dialog|open", { options });
  if (Array.isArray(sel)) sel = sel[0];
  if (sel && typeof sel === "object") sel = sel.path ?? null;
  return sel || null;
}

/** Documento con la comparación actual (ambas conexiones SIN contraseña + opciones). */
function currentComparisonDoc() {
  const strip = (c) => ({ engine: c.engine, host: c.host, port: c.port, database: c.database, user: c.user, path: c.path, windows_auth: !!c.windows_auth, tls: c.tls || "verify", ca_file: c.ca_file || "" });
  return { schemir: "comparison", version: 1, options: compareOptions, a: strip(readConfig("a")), b: strip(readConfig("b")) };
}

/** Aplica un documento de comparación a las tarjetas y a las opciones. */
function applyComparisonDoc(doc) {
  if (doc.a) applyConnProfile(document.querySelector('.card[data-side="a"]'), doc.a);
  if (doc.b) applyConnProfile(document.querySelector('.card[data-side="b"]'), doc.b);
  if (doc.options && typeof doc.options === "object") {
    compareOptions = { ...DEFAULT_OPTIONS, ...doc.options };
    try { localStorage.setItem("schemir.options", JSON.stringify(compareOptions)); } catch {}
    document.querySelectorAll("#cmp-options input[data-opt]").forEach((cb) => (cb.checked = !!compareOptions[cb.dataset.opt]));
  }
}

async function saveComparison() {
  errorBanner.hidden = true;
  const st = document.getElementById("cmp-status");
  if (st) { st.className = "conn-status"; st.textContent = ""; }
  try {
    const path = await saveFileDialog(t("cmp.save"), "comparacion.ddcmp", "Schemir", "ddcmp");
    if (path) await invoke("save_text_file", { path, content: JSON.stringify(currentComparisonDoc(), null, 2) });
  } catch (e) {
    showError(e);
  }
}

async function openComparison() {
  errorBanner.hidden = true;
  const st = document.getElementById("cmp-status");
  if (st) { st.className = "conn-status"; st.textContent = ""; }
  try {
    const path = await pickFile(t("cmp.open"), [
      { name: "Schemir", extensions: ["ddcmp", "json"] },
      { name: "*", extensions: ["*"] },
    ]);
    if (!path) return;
    const text = await invoke("read_text_file", { path });
    let doc = null;
    try { doc = JSON.parse(text); } catch {}
    if (!doc || doc.schemir !== "comparison" || (!doc.a && !doc.b)) {
      if (st) { st.className = "conn-status fail"; st.textContent = "✗ " + t("cmp.invalid"); }
      return;
    }
    applyComparisonDoc(doc);
    if (st) { st.className = "conn-status ok"; st.textContent = t("cmp.loaded"); }
  } catch (e) {
    showError(e);
  }
}

document.getElementById("save-cmp").addEventListener("click", saveComparison);
document.getElementById("open-cmp").addEventListener("click", openComparison);

// ===========================================================================
// Probar conexión + habilitación de Comparar
// ===========================================================================
const compareBtn = document.getElementById("compare-btn");
const errorBanner = document.getElementById("error");
const compareHint = document.getElementById("compare-hint");
const connOk = { a: false, b: false };

function refreshCompareState() {
  const ready = connOk.a && connOk.b;
  compareBtn.disabled = !ready || comparing;
  if (compareHint) compareHint.hidden = ready;
}

document.querySelectorAll(".card").forEach((card) => {
  const side = card.dataset.side;
  const btn = card.querySelector(".test-btn");
  const status = card.querySelector(".conn-status");
  btn.addEventListener("click", async () => {
    const cfg = readConfig(side);
    // En SQLite la "base" es un archivo: no hay servidor al que conectarse ni
    // lista que traer, así que sigue haciendo falta la ruta por adelantado.
    if (cfg.engine === "sqlite" && !cfg.path) {
      status.className = "conn-status fail";
      status.textContent = "✗ " + t("err.needPath");
      connOk[side] = false;
      refreshCompareState();
      return;
    }
    status.className = "conn-status";
    status.textContent = t("status.testing");
    btn.disabled = true;
    try {
      // Primero el servidor, que es lo que se puede probar sin saber todavía
      // qué base se quiere: de ahí sale la lista para elegirla.
      let bases = [];
      if (cfg.engine !== "sqlite") {
        bases = await invoke("list_databases", { config: cfg });
        setDbPicker(card, bases);
      }
      if (cfg.engine !== "sqlite" && !cfg.database) {
        status.className = "conn-status ok";
        status.textContent =
          "✓ " + (bases.length ? t("status.pickDb").replace("{n}", bases.length) : t("status.noDbs"));
        // Conectar al servidor no basta para comparar: falta elegir la base.
        connOk[side] = false;
        return;
      }
      const msg = await invoke("test_connection", { config: cfg });
      status.className = "conn-status ok";
      const extra = bases.length ? " · " + t("status.nDbs").replace("{n}", bases.length) : "";
      status.textContent = "✓ " + msg + extra;
      connOk[side] = true;
      rememberConn(cfg);
    } catch (e) {
      status.className = "conn-status fail";
      status.textContent = "✗ " + errText(e);
      connOk[side] = false;
    } finally {
      btn.disabled = false;
      refreshCompareState();
    }
  });

  // Examinar… (selector de archivo SQLite)
  const browse = card.querySelector(".browse-btn");
  if (browse) {
    browse.addEventListener("click", async () => {
      try {
        const path = await pickSqliteFile();
        if (path) {
          card.querySelector('input[name="path"]').value = path;
          status.className = "conn-status";
          status.textContent = "";
          connOk[side] = false;
          refreshCompareState();
        }
      } catch (e) {
        status.className = "conn-status fail";
        status.textContent = "✗ " + errText(e);
      }
    });
  }

  // Selector de conexiones recientes: al elegir, rellena la tarjeta.
  const recentSel = card.querySelector(".recent-select");
  if (recentSel) {
    recentSel.addEventListener("change", () => {
      if (recentSel.value === "") return;
      applyConnProfile(card, recentConns[Number(recentSel.value)]);
      recentSel.value = "";
    });
  }

  // Cualquier cambio invalida la conexión.
  const invalidate = () => {
    connOk[side] = false;
    refreshCompareState();
  };
  card.querySelectorAll("input").forEach((inp) => inp.addEventListener("input", invalidate));
  card.querySelectorAll(".seg").forEach((seg) => seg.addEventListener("click", invalidate));
});
refreshCompareState();
renderRecentSelectors();

// ===========================================================================
// Comparar
// ===========================================================================
compareBtn.addEventListener("click", async () => {
  errorBanner.hidden = true;
  // Lo mismo que en «Probar conexión»: sin base de datos no se compara nada
  // útil, y el error es mucho más claro aquí que en forma de esquema vacío.
  for (const side of ["a", "b"]) {
    const falta = connError(readConfig(side));
    if (falta) {
      errorBanner.hidden = false;
      errorBanner.textContent = (side === "a" ? "ORIGEN: " : "DESTINO: ") + falta;
      return;
    }
  }
  comparing = true;
  compareBtn.disabled = true;
  // Un botón gris que no se mueve durante medio minuto se lee como «se ha
  // colgado». Lo que lo desmiente no es el giro de la ruedecilla —eso es una
  // animación, y una animación también gira sola si el programa murió— sino
  // un número que avanza: si los segundos suben, el reloj del navegador sigue
  // atendiendo a esta página.
  const espera = document.getElementById("compare-wait");
  if (espera) espera.hidden = false;
  const t0 = Date.now();
  const pintaEspera = () => {
    const seg = Math.floor((Date.now() - t0) / 1000);
    compareBtn.innerHTML = '<span class="spin"></span>' + esc(t("btn.comparingS").replace("{s}", String(seg)));
  };
  pintaEspera();
  const reloj = setInterval(pintaEspera, 1000);
  try {
    const result = await invoke("compare_databases", { left: readConfig("a"), right: readConfig("b"), options: compareOptions });
    rememberConn(readConfig("a"));
    rememberConn(readConfig("b"));
    lastObjects = result.comparison?.objects || [];
    lastScript = result.script || "";
    lastUnits = result.script_units || [];
    unitKeys = new Set(lastUnits.map((u) => unitKey(u.object_type, u.name)));
    deselected = new Set(); // por defecto se sincroniza todo
    lastDiagramA = result.diagram_a || { tables: [], relations: [] };
    lastDiagramB = result.diagram_b || { tables: [], relations: [] };
    lastDiagramDiff = result.diagram_diff || { tables: [], relations: [] };
    renderResults();
    updateScriptFromSelection();
    populateDataTables();
    document.getElementById("phase-dbs").textContent = dbLabel(readConfig("a")) + "  ⇄  " + dbLabel(readConfig("b"));
    hasCompared = true;
    document.querySelector('.step[data-step="comparison"]').disabled = false;
    goToStep("comparison");
  } catch (e) {
    errorBanner.textContent = errText(e);
    errorBanner.hidden = false;
  } finally {
    clearInterval(reloj);
    if (espera) espera.hidden = true;
    comparing = false;
    compareBtn.textContent = t("btn.compare");
    refreshCompareState();
  }
});

// ===========================================================================
// Navegación por fases (Paso 1 Conexión → Paso 2 Comparación)
// ===========================================================================
let hasCompared = false;
let activeStep = "connection";

function goToStep(step) {
  activeStep = step;
  document.getElementById("step-connection").hidden = step !== "connection";
  document.getElementById("step-comparison").hidden = step !== "comparison";
  document.querySelectorAll(".step").forEach((s) => s.classList.toggle("active", s.dataset.step === step));
  window.scrollTo(0, 0);
  mideBarras();
}

// Las dos barras de arriba se quedan pegadas al desplazar, y para eso la de
// abajo necesita saber cuánto ocupa la de encima. Se mide en vez de escribir
// un número a mano: la cabecera cambia de alto con el idioma y con el ancho
// de la ventana, y un `top` fijo dejaría una rendija por la que se ven pasar
// las filas, o taparía la primera.
function mideBarras() {
  const raiz = document.documentElement.style;
  const tb = document.querySelector(".topbar");
  const ct = document.querySelector(".cmp-top");
  const alto = tb ? tb.offsetHeight : 0;
  raiz.setProperty("--topbar-h", alto + "px");
  if (ct && ct.offsetHeight) raiz.setProperty("--cmp-top-h", alto + ct.offsetHeight + "px");
}
window.addEventListener("resize", mideBarras);
document.addEventListener("DOMContentLoaded", mideBarras);

document.querySelectorAll(".stepper .step").forEach((s) => {
  s.addEventListener("click", () => {
    if (s.dataset.step === "comparison" && !hasCompared) return;
    goToStep(s.dataset.step);
  });
});

document.getElementById("back-btn").addEventListener("click", () => goToStep("connection"));

/** Etiqueta corta de una base para el encabezado del paso 2. */
function dbLabel(cfg) {
  if (cfg.engine === "sqlite") return "SQLite · " + (cfg.path.split(/[\\/]/).pop() || "—");
  return engineLabel(cfg.engine) + " · " + (cfg.database || cfg.host || "—");
}

// ===========================================================================
// Pestañas, script y diagrama
// ===========================================================================
document.querySelectorAll(".tab").forEach((tab) => {
  tab.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((x) => x.classList.toggle("active", x === tab));
    document.getElementById("tab-diff").hidden = tab.dataset.tab !== "diff";
    document.getElementById("tab-script").hidden = tab.dataset.tab !== "script";
    document.getElementById("tab-data").hidden = tab.dataset.tab !== "data";
    document.getElementById("tab-diagram").hidden = tab.dataset.tab !== "diagram";
    if (tab.dataset.tab === "diagram") renderDiagram();
  });
});

document.getElementById("copy-script").addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  const script = composeScript();
  try {
    await navigator.clipboard.writeText(script);
  } catch {
    const ta = document.createElement("textarea");
    ta.value = script;
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); } catch {}
    ta.remove();
  }
  btn.textContent = t("btn.copied");
  setTimeout(() => (btn.textContent = t("btn.copy")), 1200);
});

document.getElementById("save-script").addEventListener("click", async () => {
  errorBanner.hidden = true;
  try {
    const path = await saveSqlDialog();
    if (path) await invoke("save_text_file", { path, content: composeScript() });
  } catch (e) {
    errorBanner.textContent = errText(e);
    errorBanner.hidden = false;
  }
});

// Aplicar el script a la base B (ejecutar la migración), con confirmación.
document.getElementById("apply-script").addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  const status = document.getElementById("apply-status");
  status.className = "conn-status";
  status.textContent = "";
  const composed = composeScript();
  const included = lastUnits.length - deselected.size;
  if (lastUnits.length === 0 || included === 0) {
    status.textContent = t("apply.nothing");
    return;
  }

  let ok = false;
  try {
    ok = await askConfirm(t("apply.confirm"));
  } catch {
    ok = false;
  }
  if (!ok) return;

  const prev = btn.textContent;
  btn.disabled = true;
  btn.textContent = t("apply.applying");
  try {
    await invoke("apply_script", { config: readConfig("b"), script: composed });
    status.className = "conn-status ok";
    status.textContent = t("apply.done");
  } catch (err) {
    status.className = "conn-status fail";
    status.textContent = "✗ " + errText(err);
  } finally {
    btn.disabled = false;
    btn.textContent = prev;
  }
});

/** Confirmación nativa (diálogo de Tauri) con aspecto de advertencia. */
async function askConfirm(message) {
  const td = window.__TAURI__;
  const options = { title: "Schemir", kind: "warning" };
  if (td?.dialog?.ask) return await td.dialog.ask(message, options);
  return await invoke("plugin:dialog|ask", { message, ...options });
}

document.querySelectorAll(".diagram-toggle .seg").forEach((seg) => {
  seg.addEventListener("click", () => {
    diaSide = seg.dataset.dia;
    document.querySelectorAll(".diagram-toggle .seg").forEach((s) => s.classList.toggle("active", s === seg));
    renderDiagram();
  });
});

// ── Estado del diagrama (zoom / pan / arrastre) ──
let pan = { x: 0, y: 0, scale: 1 };
let nodePos = {};
let diaModel = null;
let diagramHooked = false;

const clampScale = (v) => Math.max(0.25, Math.min(3, v));

function applyTransform() {
  const canvas = document.getElementById("er-canvas");
  if (canvas) canvas.style.transform = `translate(${pan.x}px, ${pan.y}px) scale(${pan.scale})`;
}

/** Zoom manteniendo fijo el punto (cx, cy) relativo a la caja del diagrama. */
function zoomAt(cx, cy, factor) {
  const ns = clampScale(pan.scale * factor);
  const k = ns / pan.scale;
  pan.x = cx - (cx - pan.x) * k;
  pan.y = cy - (cy - pan.y) * k;
  pan.scale = ns;
  applyTransform();
}

/** Dibuja las relaciones como líneas entre centros (se recalcula al arrastrar). */
function drawEdges() {
  const svg = document.getElementById("er-edges");
  if (!svg || !diaModel) return;
  svg.textContent = "";
  for (const rel of diaModel.relations) {
    const a = nodePos[rel.from];
    const b = nodePos[rel.to];
    if (!a || !b) continue;
    const ax = a.x + a.w / 2, ay = a.y + a.h / 2;
    const bx = b.x + b.w / 2, by = b.y + b.h / 2;
    const line = document.createElementNS(SVGNS, "line");
    line.setAttribute("x1", bx);
    line.setAttribute("y1", by);
    line.setAttribute("x2", ax);
    line.setAttribute("y2", ay);
    line.setAttribute("class", "er-edge");
    svg.appendChild(line);
    if (rel.label) {
      const text = document.createElementNS(SVGNS, "text");
      text.setAttribute("x", (ax + bx) / 2);
      text.setAttribute("y", (ay + by) / 2 - 5);
      text.setAttribute("class", "er-edge-label");
      text.textContent = rel.label;
      svg.appendChild(text);
    }
  }
}

/** Hace que una tarjeta se pueda arrastrar (ajustando por el zoom actual). */
function makeDraggable(card, id) {
  card.addEventListener("mousedown", (e) => {
    e.stopPropagation();
    const p = nodePos[id];
    const start = { x: e.clientX, y: e.clientY, left: p.x, top: p.y };
    const move = (ev) => {
      p.x = Math.round(start.left + (ev.clientX - start.x) / pan.scale);
      p.y = Math.round(start.top + (ev.clientY - start.y) / pan.scale);
      card.style.left = p.x + "px";
      card.style.top = p.y + "px";
      drawEdges();
    };
    const up = () => {
      document.removeEventListener("mousemove", move);
      document.removeEventListener("mouseup", up);
      card.classList.remove("dragging");
    };
    document.addEventListener("mousemove", move);
    document.addEventListener("mouseup", up);
    card.classList.add("dragging");
  });
}

/** Engancha rueda (zoom) y arrastre del fondo (pan) a la caja — solo una vez. */
function hookDiagramPanZoom(box) {
  if (diagramHooked) return;
  diagramHooked = true;
  box.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      const rect = box.getBoundingClientRect();
      zoomAt(e.clientX - rect.left, e.clientY - rect.top, e.deltaY < 0 ? 1.1 : 1 / 1.1);
    },
    { passive: false }
  );
  box.addEventListener("mousedown", (e) => {
    if (e.target.closest(".er-table") || e.target.closest(".er-controls")) return;
    const start = { x: e.clientX, y: e.clientY, px: pan.x, py: pan.y };
    const move = (ev) => {
      pan.x = start.px + (ev.clientX - start.x);
      pan.y = start.py + (ev.clientY - start.y);
      applyTransform();
    };
    const up = () => {
      document.removeEventListener("mousemove", move);
      document.removeEventListener("mouseup", up);
      box.classList.remove("panning");
    };
    document.addEventListener("mousemove", move);
    document.addEventListener("mouseup", up);
    box.classList.add("panning");
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") document.getElementById("tab-diagram")?.classList.remove("maximized");
  });
}

function toggleDiagramFullscreen() {
  document.getElementById("tab-diagram").classList.toggle("maximized");
}

function renderDiagram() {
  const box = document.getElementById("diagram-box");
  const model = diaSide === "diff" ? lastDiagramDiff : diaSide === "a" ? lastDiagramA : lastDiagramB;
  diaModel = model;

  const legend = document.getElementById("diagram-legend");
  if (legend) {
    if (diaSide === "diff") {
      legend.innerHTML =
        `<span class="lg lg-a">${esc(t("status.only_in_left"))}</span>` +
        `<span class="lg lg-b">${esc(t("status.only_in_right"))}</span>` +
        `<span class="lg lg-d">${esc(t("status.different"))}</span>` +
        `<span class="lg lg-e">${esc(t("status.equal"))}</span>`;
    } else {
      legend.textContent = t("diagram.legend");
    }
  }

  box.innerHTML = "";
  if (!model || !model.tables || model.tables.length === 0) {
    box.innerHTML = `<p class="empty">${esc(t("diagram.empty"))}</p>`;
    return;
  }
  if (!window.dagre) {
    box.innerHTML = `<p class="empty">${esc(t("diagram.noEngine"))}</p>`;
    return;
  }

  pan = { x: 0, y: 0, scale: 1 };

  const controls = document.createElement("div");
  controls.className = "er-controls";
  const mkBtn = (label, title, onClick) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = label;
    b.title = title;
    b.addEventListener("click", onClick);
    return b;
  };
  controls.append(
    mkBtn("+", t("zoom.in"), () => zoomAt(box.clientWidth / 2, box.clientHeight / 2, 1.2)),
    mkBtn("−", t("zoom.out"), () => zoomAt(box.clientWidth / 2, box.clientHeight / 2, 1 / 1.2)),
    mkBtn("⤢", t("zoom.fit"), () => { pan = { x: 0, y: 0, scale: 1 }; applyTransform(); }),
    mkBtn("⛶", t("zoom.full"), toggleDiagramFullscreen)
  );
  box.appendChild(controls);

  const canvas = document.createElement("div");
  canvas.className = "er-canvas";
  canvas.id = "er-canvas";
  const svg = document.createElementNS(SVGNS, "svg");
  svg.setAttribute("class", "er-edges");
  svg.id = "er-edges";
  canvas.appendChild(svg);
  box.appendChild(canvas);

  // Crear y medir las tarjetas.
  const cards = {};
  for (const tbl of model.tables) {
    const card = buildTableCard(tbl);
    card.style.position = "absolute";
    card.style.visibility = "hidden";
    canvas.appendChild(card);
    cards[tbl.id] = card;
  }

  // Layout inicial con dagre.
  const g = new window.dagre.graphlib.Graph();
  g.setGraph({ rankdir: "TB", nodesep: 44, ranksep: 72, marginx: 24, marginy: 24 });
  g.setDefaultEdgeLabel(() => ({}));
  for (const tbl of model.tables) {
    const r = cards[tbl.id].getBoundingClientRect();
    g.setNode(tbl.id, { width: Math.ceil(r.width), height: Math.ceil(r.height) });
  }
  for (const rel of model.relations) {
    if (cards[rel.from] && cards[rel.to]) g.setEdge(rel.to, rel.from);
  }
  window.dagre.layout(g);

  // Posicionar, guardar posición y hacer arrastrable cada tarjeta.
  nodePos = {};
  for (const tbl of model.tables) {
    const n = g.node(tbl.id);
    const x = Math.round(n.x - n.width / 2);
    const y = Math.round(n.y - n.height / 2);
    nodePos[tbl.id] = { x, y, w: n.width, h: n.height };
    const card = cards[tbl.id];
    card.style.left = x + "px";
    card.style.top = y + "px";
    card.style.visibility = "visible";
    makeDraggable(card, tbl.id);
  }

  const gw = Math.ceil(g.graph().width) || 400;
  const gh = Math.ceil(g.graph().height) || 300;
  canvas.style.width = gw + "px";
  canvas.style.height = gh + "px";
  svg.setAttribute("width", gw);
  svg.setAttribute("height", gh);

  drawEdges();
  applyTransform();
  hookDiagramPanZoom(box);
}

function buildTableCard(tbl) {
  const card = document.createElement("div");
  const stClass = { only_in_left: "st-left", only_in_right: "st-right", different: "st-diff", equal: "st-equal" }[tbl.status] || "";
  card.className = "er-table" + (stClass ? " " + stClass : "");
  const rows = tbl.columns
    .map((c) => `<tr><td class="er-c-name">${esc(c.name)}</td><td class="er-c-type">${esc(c.data_type)}</td><td class="er-c-key">${keyBadge(c.key)}</td></tr>`)
    .join("");
  card.innerHTML =
    `<div class="er-title">${esc(tbl.name)}</div>` +
    `<table class="er-grid"><thead><tr><th>${esc(t("diag.field"))}</th><th>${esc(t("diag.type"))}</th><th>${esc(t("diag.key"))}</th></tr></thead><tbody>${rows}</tbody></table>`;
  return card;
}

function keyBadge(key) {
  if (!key) return "";
  const pk = key.includes("PK") ? '<span class="k-pk">PK</span>' : "";
  const fk = key.includes("FK") ? '<span class="k-fk">FK</span>' : "";
  return [pk, fk].filter(Boolean).join(" ");
}

// ===========================================================================
// Exportar el diagrama (PNG / SVG)
// ===========================================================================
// Paleta clara fija para la exportación: el diagrama debe verse bien al pegarlo
// en un documento, sin importar si la app está en modo claro u oscuro.
const EXPORT = { bg: "#ffffff", card: "#ffffff", text: "#1f2933", muted: "#6b7280", edge: "#94a3b8", sep: "#eef2f6" };
const EXPORT_ST = {
  only_in_left:  { border: "#14b8a6", band: "#ccfbf1", bandText: "#0f766e" },
  only_in_right: { border: "#38bdf8", band: "#e0f2fe", bandText: "#0369a1" },
  different:     { border: "#f59e0b", band: "#fef3c7", bandText: "#92400e" },
  equal:         { border: "#cbd5e1", band: "#f1f5f9", bandText: "#64748b" },
  "":            { border: "#cbd5e1", band: "#f1f5f9", bandText: "#334155" },
};
const EXP_FONT = "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif";
const TITLE_H = 34, HEAD_H = 26;

/** Ancho aproximado de un texto (para truncar sin medir en el DOM). */
const textW = (s, px) => String(s).length * px * 0.58;

/** Trunca un texto con «…» para que no exceda maxW píxeles. */
function fitText(s, maxW, px) {
  s = String(s);
  if (maxW <= 0) return "";
  if (textW(s, px) <= maxW) return s;
  let n = s.length;
  while (n > 0 && textW(s.slice(0, n) + "…", px) > maxW) n--;
  return n > 0 ? s.slice(0, n) + "…" : "…";
}

function pill(x, cy, label, fill, color) {
  const w = 22, h = 15;
  return (
    `<rect x="${x}" y="${(cy - h / 2).toFixed(1)}" width="${w}" height="${h}" rx="4" fill="${fill}"/>` +
    `<text x="${x + w / 2}" y="${cy.toFixed(1)}" font-size="9.5" font-weight="700" fill="${color}" text-anchor="middle" dominant-baseline="middle">${label}</text>`
  );
}

/** Serializa el diagrama actual (modelo + posiciones) a un SVG independiente. */
function buildDiagramSvg() {
  const model = diaModel;
  const ids = Object.keys(nodePos);
  if (!model || !model.tables || !ids.length) return null;

  let minX = Infinity, minY = Infinity, maxX = -Infinity, maxY = -Infinity;
  for (const id of ids) {
    const p = nodePos[id];
    minX = Math.min(minX, p.x); minY = Math.min(minY, p.y);
    maxX = Math.max(maxX, p.x + p.w); maxY = Math.max(maxY, p.y + p.h);
  }
  const PAD = 24;
  const W = Math.ceil(maxX - minX) + PAD * 2;
  const H = Math.ceil(maxY - minY) + PAD * 2;
  const ox = PAD - minX, oy = PAD - minY;

  const parts = [];

  // Relaciones (debajo de las tarjetas).
  for (const rel of model.relations) {
    const a = nodePos[rel.from], b = nodePos[rel.to];
    if (!a || !b) continue;
    const ax = a.x + a.w / 2 + ox, ay = a.y + a.h / 2 + oy;
    const bx = b.x + b.w / 2 + ox, by = b.y + b.h / 2 + oy;
    parts.push(`<line x1="${bx.toFixed(1)}" y1="${by.toFixed(1)}" x2="${ax.toFixed(1)}" y2="${ay.toFixed(1)}" stroke="${EXPORT.edge}" stroke-width="1.5"/>`);
    if (rel.label) {
      const mx = (ax + bx) / 2, my = (ay + by) / 2 - 5;
      const lw = textW(rel.label, 11) + 8;
      parts.push(`<rect x="${(mx - lw / 2).toFixed(1)}" y="${(my - 11).toFixed(1)}" width="${lw.toFixed(1)}" height="15" rx="3" fill="${EXPORT.bg}" opacity="0.85"/>`);
      parts.push(`<text x="${mx.toFixed(1)}" y="${my.toFixed(1)}" font-size="11" fill="${EXPORT.muted}" text-anchor="middle">${esc(rel.label)}</text>`);
    }
  }

  // Tarjetas.
  for (const tbl of model.tables) {
    const p = nodePos[tbl.id];
    if (!p) continue;
    const x = p.x + ox, y = p.y + oy, w = p.w, h = p.h;
    const st = EXPORT_ST[tbl.status] || EXPORT_ST[""];
    const cols = tbl.columns || [];
    const rowsArea = Math.max(0, h - TITLE_H - HEAD_H);
    const rowH = cols.length ? rowsArea / cols.length : rowsArea;
    const nameX = x + 12, typeX = x + Math.round(w * 0.5), keyX = x + Math.round(w * 0.82);

    parts.push(`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="9" fill="${EXPORT.card}" stroke="${st.border}" stroke-width="1.5"/>`);
    // Banda de título (esquinas superiores redondeadas).
    parts.push(
      `<path d="M${x + 1.5},${y + TITLE_H} L${x + 1.5},${y + 9} Q${x + 1.5},${y + 1.5} ${x + 9},${y + 1.5} ` +
      `L${x + w - 9},${y + 1.5} Q${x + w - 1.5},${y + 1.5} ${x + w - 1.5},${y + 9} L${x + w - 1.5},${y + TITLE_H} Z" fill="${st.band}"/>`
    );
    parts.push(`<text x="${x + 12}" y="${(y + TITLE_H / 2 + 1).toFixed(1)}" font-size="13" font-weight="700" fill="${st.bandText}" dominant-baseline="middle">${esc(fitText(tbl.name, w - 24, 13))}</text>`);

    // Encabezados de columna.
    const hy = (y + TITLE_H + HEAD_H / 2).toFixed(1);
    parts.push(`<text x="${nameX}" y="${hy}" font-size="10.5" fill="${EXPORT.muted}" dominant-baseline="middle">${esc(t("diag.field"))}</text>`);
    parts.push(`<text x="${typeX}" y="${hy}" font-size="10.5" fill="${EXPORT.muted}" dominant-baseline="middle">${esc(t("diag.type"))}</text>`);
    parts.push(`<text x="${keyX}" y="${hy}" font-size="10.5" fill="${EXPORT.muted}" dominant-baseline="middle">${esc(t("diag.key"))}</text>`);
    parts.push(`<line x1="${x + 1}" y1="${y + TITLE_H + HEAD_H}" x2="${x + w - 1}" y2="${y + TITLE_H + HEAD_H}" stroke="${EXPORT.sep}" stroke-width="1"/>`);

    // Filas.
    cols.forEach((c, i) => {
      const ry = y + TITLE_H + HEAD_H + i * rowH;
      const cy = ry + rowH / 2;
      if (i > 0) parts.push(`<line x1="${x + 1}" y1="${ry.toFixed(1)}" x2="${x + w - 1}" y2="${ry.toFixed(1)}" stroke="${EXPORT.sep}" stroke-width="1"/>`);
      parts.push(`<text x="${nameX}" y="${cy.toFixed(1)}" font-size="12" fill="${EXPORT.text}" dominant-baseline="middle">${esc(fitText(c.name, typeX - nameX - 8, 12))}</text>`);
      parts.push(`<text x="${typeX}" y="${cy.toFixed(1)}" font-size="11.5" fill="${EXPORT.muted}" dominant-baseline="middle">${esc(fitText(c.data_type, keyX - typeX - 6, 11.5))}</text>`);
      let kx = keyX;
      const key = c.key || "";
      if (key.includes("PK")) { parts.push(pill(kx, cy, "PK", "#fde68a", "#92400e")); kx += 26; }
      if (key.includes("FK")) { parts.push(pill(kx, cy, "FK", "#bae6fd", "#075985")); }
    });
  }

  const svg =
    `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}" font-family="${EXP_FONT}">` +
    `<rect x="0" y="0" width="${W}" height="${H}" fill="${EXPORT.bg}"/>` +
    parts.join("") +
    `</svg>`;
  return { svg, width: W, height: H };
}

/** Rasteriza un SVG a bytes PNG mediante un canvas (sin dependencias externas). */
async function svgToPngBytes(svg, width, height) {
  let scale = 2;
  const maxSide = Math.max(width, height);
  if (maxSide * scale > 4096) scale = Math.max(1, 4096 / maxSide);

  const blob = new Blob([svg], { type: "image/svg+xml;charset=utf-8" });
  const url = URL.createObjectURL(blob);
  try {
    const img = new Image();
    await new Promise((res, rej) => {
      img.onload = () => res();
      img.onerror = () => rej(new Error("No se pudo rasterizar el diagrama."));
      img.src = url;
    });
    const canvas = document.createElement("canvas");
    canvas.width = Math.max(1, Math.round(width * scale));
    canvas.height = Math.max(1, Math.round(height * scale));
    const ctx = canvas.getContext("2d");
    ctx.scale(scale, scale);
    ctx.drawImage(img, 0, 0, width, height);
    const out = await new Promise((res, rej) =>
      canvas.toBlob((b) => (b ? res(b) : rej(new Error("No se pudo generar el PNG."))), "image/png")
    );
    return new Uint8Array(await out.arrayBuffer());
  } finally {
    URL.revokeObjectURL(url);
  }
}

function exportBaseName() {
  return diaSide === "a" ? "diagrama-origen-a" : diaSide === "b" ? "diagrama-destino-b" : "diagrama-diferencias";
}

function showError(e) {
  errorBanner.textContent = errText(e);
  errorBanner.hidden = false;
}

async function exportDiagramSvg() {
  errorBanner.hidden = true;
  const out = buildDiagramSvg();
  if (!out) return;
  try {
    const path = await saveFileDialog(t("btn.exportSvg"), exportBaseName() + ".svg", "SVG", "svg");
    if (path) await invoke("save_text_file", { path, content: out.svg });
  } catch (e) {
    showError(e);
  }
}

async function exportDiagramPng() {
  errorBanner.hidden = true;
  const out = buildDiagramSvg();
  if (!out) return;
  try {
    const bytes = await svgToPngBytes(out.svg, out.width, out.height);
    const path = await saveFileDialog(t("btn.exportPng"), exportBaseName() + ".png", "PNG", "png");
    if (path) await invoke("save_binary_file", { path, data: Array.from(bytes) });
  } catch (e) {
    showError(e);
  }
}

document.getElementById("export-png").addEventListener("click", exportDiagramPng);
document.getElementById("export-svg").addEventListener("click", exportDiagramSvg);

// ===========================================================================
// Exportar informe de diferencias (HTML autónomo, imprimible a PDF)
// ===========================================================================
const REPORT_CSS = `
*{box-sizing:border-box}
body{margin:0;font-family:-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif;color:#1f2933;background:#f1f5f9;padding:32px;line-height:1.45}
header,section.summary,h2,.obj,pre.script,.empty,footer{max-width:900px;margin-left:auto;margin-right:auto}
h1{margin:0;font-size:26px;letter-spacing:-.5px}
.sub{margin:2px 0 10px;color:#475569;font-size:15px}
.meta{margin:2px 0;color:#64748b;font-size:13px}
section.summary{margin-top:0;margin-bottom:24px;display:flex;gap:12px;flex-wrap:wrap}
.summary .s{flex:1;min-width:120px;background:#fff;border:1px solid #e2e8f0;border-radius:10px;padding:12px 14px}
.summary .n{font-size:24px;font-weight:700}
.summary .l{font-size:12px;color:#64748b}
.s-only_in_left .n{color:#0f766e}.s-only_in_right .n{color:#0369a1}.s-different .n{color:#b45309}.s-equal .n{color:#64748b}
h2{margin-top:26px;margin-bottom:12px;font-size:16px;color:#334155;border-bottom:1px solid #e2e8f0;padding-bottom:6px}
.obj{margin-bottom:10px;background:#fff;border:1px solid #e2e8f0;border-left-width:4px;border-radius:8px;padding:10px 14px}
.obj.st-only_in_left{border-left-color:#14b8a6}.obj.st-only_in_right{border-left-color:#38bdf8}.obj.st-different{border-left-color:#f59e0b}
.oh{display:flex;align-items:center;gap:10px}
.ot{font-size:11px;text-transform:uppercase;letter-spacing:.5px;color:#94a3b8}
.on{font-weight:600;font-size:15px}
.ob{margin-left:auto;font-size:11px;font-weight:600;padding:2px 9px;border-radius:999px}
.b-only_in_left{background:#ccfbf1;color:#0f766e}.b-only_in_right{background:#e0f2fe;color:#0369a1}.b-different{background:#fef3c7;color:#92400e}
table.det{width:100%;border-collapse:collapse;margin-top:8px;font-size:13px}
table.det th{text-align:left;color:#64748b;font-weight:600;padding:4px 8px;border-bottom:1px solid #e2e8f0;font-size:12px}
table.det td{padding:4px 8px;border-bottom:1px solid #f1f5f9;vertical-align:top;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:12px}
pre.script{background:#0f172a;color:#e2e8f0;padding:16px;border-radius:10px;overflow:auto;font-size:12.5px;line-height:1.5;font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}
.empty{color:#64748b}
footer{margin-top:30px;color:#94a3b8;font-size:12px;text-align:center}
@media print{body{background:#fff;padding:0}.obj,.summary .s{break-inside:avoid}pre.script{background:#f8fafc;color:#0f172a;border:1px solid #e2e8f0}}
`;

/** Arma un informe HTML autónomo con el resumen, las diferencias y el script. */
function buildReportHtml() {
  const dbs = (document.getElementById("phase-dbs")?.textContent || "").trim();
  const now = new Date().toLocaleString(lang === "en" ? "en-US" : "es-ES");

  const counts = { only_in_left: 0, only_in_right: 0, different: 0, equal: 0 };
  for (const o of lastObjects) counts[o.status]++;
  const summary = Object.keys(STATUS)
    .map((k) => `<div class="s s-${k}"><div class="n">${counts[k]}</div><div class="l">${esc(t("status." + k))}</div></div>`)
    .join("");

  const changed = lastObjects.filter((o) => o.status !== "equal");
  const objs = changed
    .map((o) => {
      const det =
        o.details && o.details.length
          ? `<table class="det"><thead><tr><th>${esc(t("detail.field"))}</th><th>${esc(t("detail.a"))}</th><th>${esc(t("detail.b"))}</th></tr></thead><tbody>` +
            o.details.map((d) => `<tr><td>${esc(d.field)}</td><td>${esc(d.left ?? "—")}</td><td>${esc(d.right ?? "—")}</td></tr>`).join("") +
            `</tbody></table>`
          : "";
      return (
        `<div class="obj st-${o.status}"><div class="oh">` +
        `<span class="ot">${esc(typeLabel(o.object_type))}</span>` +
        `<span class="on">${esc(o.name)}</span>` +
        `<span class="ob b-${o.status}">${esc(t("status." + o.status))}</span>` +
        `</div>${det}</div>`
      );
    })
    .join("");

  const script = lastScript && lastScript.trim() ? esc(lastScript) : esc(t("script.none"));

  return (
    `<!doctype html><html lang="${lang}"><head><meta charset="utf-8">` +
    `<title>Schemir — ${esc(t("report.title"))}</title><style>${REPORT_CSS}</style></head><body>` +
    `<header><h1>Schemir</h1><p class="sub">${esc(t("report.title"))}</p>` +
    (dbs ? `<p class="meta">${esc(dbs)}</p>` : "") +
    `<p class="meta">${esc(t("report.generated"))}: ${esc(now)}</p></header>` +
    `<section class="summary">${summary}</section>` +
    `<h2>${esc(t("report.objects"))}</h2>` +
    (changed.length ? objs : `<p class="empty">${esc(t("report.noChanges"))}</p>`) +
    `<h2>${esc(t("report.script"))}</h2><pre class="script">${script}</pre>` +
    `<footer>Schemir · github.com/marlontaro/Schemir</footer>` +
    `</body></html>`
  );
}

async function exportReport() {
  errorBanner.hidden = true;
  if (!lastObjects || !lastObjects.length) return;
  try {
    const html = buildReportHtml();
    const path = await saveFileDialog(t("btn.report"), "informe-schemir.html", "HTML", "html");
    if (path) await invoke("save_text_file", { path, content: html });
  } catch (e) {
    showError(e);
  }
}

document.getElementById("export-report").addEventListener("click", exportReport);

// ===========================================================================
// Selección de sincronización: elegir qué objetos entran en el script
// ===========================================================================
function targetDialectLabel() {
  return engineLabel(readConfig("b").engine);
}

function syncHeader() {
  return [
    "-- ============================================================",
    "-- Script de sincronización generado por Schemir",
    "-- Deja el DESTINO igual que el ORIGEN",
    "-- Motor destino: " + targetDialectLabel(),
    "-- (!) Revísalo y respalda el destino antes de ejecutarlo.",
    "-- ============================================================",
  ].join("\n");
}

/** Compone el script con SOLO las unidades marcadas (en el orden del backend). */
function composeScript() {
  const units = lastUnits || [];
  if (!units.length) return lastScript || t("script.none");
  const included = units.filter((u) => !deselected.has(unitKey(u.object_type, u.name)));
  const header = syncHeader();
  if (!included.length) return header + "\n\n-- " + t("script.noneSel") + "\n";
  let out = header + "\n\n";
  let section = null;
  for (const u of included) {
    if (u.section !== section) {
      out += `-- ─── ${u.section} ───\n`;
      section = u.section;
    }
    out += u.sql.replace(/\s+$/, "") + "\n\n";
  }
  return out.replace(/\s+$/, "") + "\n";
}

/** Refresca el cuadro del script y la barra de selección. */
function updateScriptFromSelection() {
  const box = document.getElementById("script-box");
  if (box) box.innerHTML = highlightSql(composeScript());
  updateSelUI();
}

/** Actualiza el contador y la casilla maestra "Sincronizar todo". */
function updateSelUI() {
  const total = lastUnits.length;
  const inc = total - deselected.size;
  const bar = document.getElementById("sel-bar");
  if (bar) bar.hidden = total === 0;
  const cnt = document.getElementById("sel-count");
  if (cnt) cnt.textContent = total ? t("sel.count").replace("{0}", inc).replace("{1}", total) : "";
  const master = document.getElementById("sel-all-cb");
  if (master) {
    master.checked = total > 0 && inc === total;
    master.indeterminate = inc > 0 && inc < total;
    master.disabled = total === 0;
  }
}

/** Marca o desmarca todas las unidades a la vez. */
function setAllSelected(sel) {
  deselected = new Set();
  if (!sel) for (const u of lastUnits) deselected.add(unitKey(u.object_type, u.name));
  renderRows();
  updateScriptFromSelection();
}

document.getElementById("sel-all-cb").addEventListener("change", (e) => setAllSelected(e.target.checked));

// ===========================================================================
// Comparar DATOS de filas (por tabla)
// ===========================================================================
/** Llena el selector con las tablas que existen en A y B (iguales o distintas). */
function populateDataTables() {
  const sel = document.getElementById("data-table");
  if (!sel) return;
  const inBoth = lastObjects
    .filter((o) => o.object_type === "Tabla" && (o.status === "different" || o.status === "equal"))
    .map((o) => o.name);
  sel.innerHTML = inBoth.length
    ? inBoth.map((n) => `<option value="${esc(n)}">${esc(n)}</option>`).join("")
    : `<option value="">${esc(t("data.noTables"))}</option>`;
  // Estado inicial del panel.
  lastDataDml = "";
  document.getElementById("data-summary").innerHTML = "";
  document.getElementById("data-result").hidden = true;
  document.getElementById("data-grid-wrap").hidden = true;
  const empty = document.getElementById("data-empty");
  empty.hidden = false;
  empty.textContent = inBoth.length ? t("data.hint") : t("data.noTables");
}

function renderDataResult(cmp) {
  const summary = document.getElementById("data-summary");
  const result = document.getElementById("data-result");
  const empty = document.getElementById("data-empty");
  if (cmp.note) {
    summary.innerHTML = "";
    result.hidden = true;
    document.getElementById("data-grid-wrap").hidden = true;
    empty.hidden = false;
    empty.textContent = cmp.note;
    lastDataDml = "";
    return;
  }
  empty.hidden = true;
  const tiles = [
    ["left", cmp.only_in_left, "data.leftRows"],
    ["right", cmp.only_in_right, "data.rightRows"],
    ["diff", cmp.different, "data.diffRows"],
    ["equal", cmp.equal, "data.equalRows"],
  ];
  // Fichas, no tarjetas. Y de solo lectura: las de «Diferencias» filtran al
  // pulsarlas, estas no, asi que no deben parecer pulsables.
  summary.innerHTML = tiles
    .map(([st, n, k]) => `<span class="chip ro d-${st}"><span class="dot"></span><b class="chip-n">${n.toLocaleString(lang === "en" ? "en" : "es")}</b>${esc(t(k))}</span>`)
    .join("");
  renderDataGrid(cmp);
  lastDataDml = cmp.dml || "";
  // El script ya lo dice en su cabecera, pero quien pulsa «Aplicar a B» no lo
  // ha leido: el aviso tiene que estar donde esta el boton.
  // La tabla no cabia y se comparo por pasadas. Las cuentas y el script son
  // los mismos, pero la cuadricula no puede ensenar los valores ANTERIORES de
  // lo que cambio, y quien la mira tiene que saberlo.
  const porPasadas = document.getElementById("data-paged");
  porPasadas.hidden = !cmp.paged;
  if (cmp.paged) porPasadas.textContent = t("data.paged");

  const cortado = document.getElementById("data-cut");
  cortado.hidden = !cmp.dml_truncated;
  if (cmp.dml_truncated) {
    const total = cmp.only_in_left + cmp.different + cmp.only_in_right;
    cortado.textContent = t("data.cut").replace("{n}", total.toLocaleString(lang === "en" ? "en" : "es"));
  }
  document.getElementById("data-box").innerHTML = highlightSql(lastDataDml || t("data.none"));
  result.hidden = false;
}

/** Cuadrícula con una muestra de las filas que difieren (más legible que el DML). */
function renderDataGrid(cmp) {
  const gw = document.getElementById("data-grid-wrap");
  const grid = document.getElementById("data-grid");
  const note = document.getElementById("data-grid-note");
  const sample = cmp.sample || [];
  if (!sample.length) {
    gw.hidden = true;
    return;
  }
  const cols = cmp.columns || [];
  const opBadge = { insert: "left", update: "diff", delete: "right" };
  const opKey = { insert: "data.opInsert", update: "data.opUpdate", delete: "data.opDelete" };
  const head = `<thead><tr><th class="op-col"></th>${cols.map((c) => `<th>${esc(c)}</th>`).join("")}</tr></thead>`;
  const body =
    "<tbody>" +
    sample
      .map((r) => {
        const badge = opBadge[r.op] || "equal";
        const old = r.op === "update" ? r.old_cells || null : null;
        const cells = (r.cells || [])
          .map((v, i) => {
            const val = v === null || v === undefined ? '<span class="null">NULL</span>' : esc(v);
            const changed = old && (old[i] ?? null) !== (v ?? null);
            if (!changed) return `<td>${val}</td>`;
            const ov = old[i];
            const oldTxt = ov === null || ov === undefined ? "NULL" : String(ov);
            return `<td class="changed" title="${esc(t("data.wasLabel"))}: ${esc(oldTxt)}">${val}</td>`;
          })
          .join("");
        return `<tr><td class="op-col"><span class="badge ${badge}"><span class="dot"></span>${esc(t(opKey[r.op] || ""))}</span></td>${cells}</tr>`;
      })
      .join("") +
    "</tbody>";
  grid.innerHTML = head + body;
  gw.hidden = false;
  const total = cmp.only_in_left + cmp.only_in_right + cmp.different;
  if (sample.length < total) {
    note.hidden = false;
    note.textContent = t("data.gridMore").replace("{0}", sample.length).replace("{1}", total);
  } else {
    note.hidden = true;
  }
}

document.getElementById("compare-data").addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  const table = document.getElementById("data-table").value;
  const status = document.getElementById("data-status");
  status.className = "conn-status";
  status.textContent = "";
  if (!table) return;
  btn.disabled = true;
  // Lo mismo que en el boton de comparar esquemas, y por lo mismo: una tabla
  // de varios miles de filas tarda, y un boton gris quieto se lee como «se ha
  // colgado». Lo que lo desmiente no es una ruedecilla girando —eso gira igual
  // si el programa murio— sino un numero que sube.
  const t0 = Date.now();
  const pinta = () => {
    const seg = Math.floor((Date.now() - t0) / 1000);
    btn.innerHTML = '<span class="spin"></span>' + esc(t("data.comparingS").replace("{s}", String(seg)));
  };
  pinta();
  const reloj = setInterval(pinta, 1000);
  status.className = "conn-status";
  status.textContent = t("data.working");
  try {
    const cmp = await invoke("compare_data", { left: readConfig("a"), right: readConfig("b"), table });
    renderDataResult(cmp);
    status.textContent = "";
  } catch (err) {
    status.className = "conn-status fail";
    status.textContent = "✗ " + errText(err);
  } finally {
    clearInterval(reloj);
    btn.disabled = false;
    btn.textContent = t("btn.compareData");
  }
});

document.getElementById("copy-data").addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  try {
    await navigator.clipboard.writeText(lastDataDml);
  } catch {
    const ta = document.createElement("textarea");
    ta.value = lastDataDml;
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); } catch {}
    ta.remove();
  }
  btn.textContent = t("btn.copied");
  setTimeout(() => (btn.textContent = t("btn.copy")), 1200);
});

document.getElementById("save-data").addEventListener("click", async () => {
  errorBanner.hidden = true;
  try {
    const path = await saveSqlDialog();
    if (path) await invoke("save_text_file", { path, content: lastDataDml });
  } catch (e) {
    showError(e);
  }
});

document.getElementById("apply-data").addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  const status = document.getElementById("apply-data-status");
  status.className = "conn-status";
  status.textContent = "";
  if (!lastDataDml || !lastDataDml.trim()) return;
  let ok = false;
  try { ok = await askConfirm(t("apply.confirm")); } catch { ok = false; }
  if (!ok) return;
  const prev = btn.textContent;
  btn.disabled = true;
  btn.textContent = t("apply.applying");
  try {
    await invoke("apply_script", { config: readConfig("b"), script: lastDataDml });
    status.className = "conn-status ok";
    status.textContent = t("apply.done");
  } catch (err) {
    status.className = "conn-status fail";
    status.textContent = "✗ " + errText(err);
  } finally {
    btn.disabled = false;
    btn.textContent = prev;
  }
});

// ===========================================================================
// Diseñador de modelos, al estilo de ERwin
// ===========================================================================
// Las tres cosas que lo hacen un modelador y no un dibujador de cajas:
//   · el tipo de dato se ELIGE de la lista del motor y el diseñador sabe si
//     lleva longitud, las dos cifras de precisión y escala, o nada;
//   · las tablas pertenecen a un ESQUEMA, que se puede crear y asignar;
//   · las relaciones se tiran ARRASTRANDO de una columna a otra, y al soltar
//     aparece el diálogo que las nombra.
// El catálogo de tipos no vive aquí: lo da el núcleo (`crates/core/src/types.rs`,
// comando `dialect_info`), que es quien sabe de motores y tiene las pruebas.

const DZ_DIALECT_DEFAULT = "sqlserver";

let design = loadDesign();
let lastDesignOut = "";

/** Catálogo del motor elegido, tal como lo devuelve el núcleo. Queda en `null`
 *  si el comando no respondió; entonces el tipo se escribe a mano, que es lo
 *  que hacía el diseñador antes de existir el catálogo. */
let dz = null;
const dzCache = {};
/** Lo que menos puede medir de alto una tarjeta: la cabecera, una fila de la
 *  clave y un par de columnas. Por debajo de eso la tarjeta no dice ni de qué
 *  tabla es, y lo que queda no se lee. */
const DZ_MIN_H = 140;
/** Relación que se está tirando con el ratón, o `null`. */
let dzLink = null;

function loadDesign() {
  let d = null;
  try { d = JSON.parse(localStorage.getItem("schemir.design") || "null"); } catch {}
  if (!d || !Array.isArray(d.tables)) d = {};
  return migrateDesign({ tables: [], relations: [], schemas: [], domains: [], seq: 1, dialect: DZ_DIALECT_DEFAULT, version: "", ...d });
}

/** Pone al día un modelo guardado por una versión anterior del diseñador: antes
 *  el tipo era un texto libre ("varchar(50)") y ahora son tres campos, y no
 *  había ni esquemas ni nombre de relación. */
function migrateDesign(d) {
  if (!Array.isArray(d.schemas)) d.schemas = [];
  if (!Array.isArray(d.domains)) d.domains = [];
  for (const dm of d.domains) {
    if (typeof dm.def !== "string") dm.def = "";
    // La definicion y la regla son del DOMINIO, no de cada columna que lo use:
    // «Importe» es decimal(18,2), empieza en 0 y no puede ser negativo, y eso
    // se escribe una vez. Columnas de modelos viejos no las traen.
    if (typeof dm.note !== "string") dm.note = "";
    if (typeof dm.check !== "string") dm.check = "";
  }
  // Las reglas de nomenclatura son del modelo: viajan con el en el XML, porque
  // el glosario de una casa no se vuelve a escribir en cada equipo.
  if (d.naming && typeof d.naming === "object" && !Array.isArray(d.naming.words)) d.naming.words = [];
  if (!Array.isArray(d.areas)) d.areas = [];
  for (const a of d.areas) {
    a.name = String(a.name || "");
    // Un area no es duena de nada: si la tabla ya no esta, lo que sobra es el
    // apunte, no la tabla.
    a.tables = (Array.isArray(a.tables) ? a.tables : []).filter((id) => d.tables.some((x) => x.id === id));
    if (!a.pos || typeof a.pos !== "object") a.pos = {};
    for (const k of Object.keys(a.pos)) if (!a.tables.includes(k)) delete a.pos[k];
  }
  d.areas = d.areas.filter((a) => a.name);
  // El area que se estaba mirando, como la vista. Si ya no existe, se mira todo.
  if (!d.areas.some((a) => a.name === d.area)) d.area = "";
  // La vista es una preferencia del modelo, como el motor y la versión: al
  // abrirlo se vuelve a la que se estaba mirando.
  d.view = d.view === "logical" ? "logical" : "physical";
  for (const tbl of d.tables) {
    if (typeof tbl.schema !== "string") tbl.schema = "";
    if (typeof tbl.color !== "string") tbl.color = "";
    if (typeof tbl.logical !== "string") tbl.logical = "";
    if (typeof tbl.note !== "string") tbl.note = "";
    tbl.columns = tbl.columns || [];
    // Un indice nombra sus columnas, asi que una que ya no esta deja de estar
    // en el indice; el que se queda sin ninguna se va con ellas, igual que una
    // relacion sin pares.
    tbl.indexes = (Array.isArray(tbl.indexes) ? tbl.indexes : [])
      .map((ix) => ({
        name: String(ix.name || ""),
        unique: !!ix.unique,
        cols: (Array.isArray(ix.cols) ? ix.cols : [])
          .map(String)
          .filter((n) => tbl.columns.some((c) => c.name === n)),
      }))
      .filter((ix) => ix.cols.length);
    // Una comprobacion sin condicion no dice nada, pero el nombre ya escrito no
    // se tira: la fila se queda para poder terminarla, igual que en pantalla.
    tbl.checks = (Array.isArray(tbl.checks) ? tbl.checks : [])
      .map((k) => ({ name: String(k.name || ""), expr: String(k.expr || "") }));
    for (const col of tbl.columns) {
      if (col.a === undefined && col.b === undefined) Object.assign(col, splitType(col.type));
      col.a = col.a ?? "";
      col.b = col.b ?? "";
      col.auto = col.auto || "";
      if (typeof col.logical !== "string") col.logical = "";
      if (typeof col.domain !== "string") col.domain = "";
      if (typeof col.def !== "string") col.def = "";
      // La expresion de una columna calculada. Va aparte del valor por
      // defecto aunque comparta casilla: un DEFAULT se escribe una vez al
      // insertar y una expresion se recalcula sola, y guardarlos en el
      // mismo sitio haria que cambiar de un modo a otro borrara el otro.
      if (typeof col.calc !== "string") col.calc = "";
      if (typeof col.note !== "string") col.note = "";
    }
  }
  for (const r of d.relations) {
    r.name = r.name || "";
    r.onDelete = r.onDelete || "";
    r.onUpdate = r.onUpdate || "";
    r.verb = r.verb || "";
    r.verbInv = r.verbInv || "";
    // Antes una relación era un par suelto de columnas. Ahora es una LISTA de
    // pares, porque una clave foránea puede tener varias columnas. Se normaliza
    // aquí, de una vez, para que ningún otro sitio tenga que mirar las dos
    // formas: a partir de este punto solo existe `cols`.
    if (!Array.isArray(r.cols)) r.cols = [{ from: r.fromCol || "", to: r.toCol || "" }];
    r.cols = r.cols.filter((p) => p && p.from && p.to);
    delete r.fromCol;
    delete r.toCol;
  }
  // Una relación sin ninguna columna no dice nada y no se puede escribir en SQL.
  d.relations = d.relations.filter((r) => r.cols.length);
  return d;
}

function saveDesign() {
  dzHistApunta();
  try { localStorage.setItem("schemir.design", JSON.stringify(design)); } catch {}
}

// ── El zoom del lienzo ──────────────────────────────────────────────────────
// Las tarjetas y las lineas viven dentro de un envoltorio y lo que se escala es
// EL ENVOLTORIO, no cada cosa. Es lo que hace que las lineas no haya que
// recalcularlas: `cardBox` mide con `offsetLeft`/`offsetWidth`, que son medidas
// de maquetacion y a las que una transformacion CSS no toca. El SVG se dibuja
// en las mismas coordenadas de siempre y la escala se lo lleva todo junto.
//
// Son DOS capas y no una. La de dentro lleva la transformacion y mide en
// coordenadas del modelo; la de fuera no lleva ninguna y mide ya en pixeles de
// pantalla. Hace falta porque el navegador NO encoge la zona por la que se
// desplaza el lienzo al escalar lo de dentro: con una sola capa, un modelo al
// 60 % se veia entero y aun asi dejaba quinientos pixeles de desplazamiento
// hacia un hueco vacio. La de fuera, que ya viene medida en lo que de verdad
// ocupa, es la que el lienzo mira para saber cuanto hay que desplazar.
//
// Lo que si hay que dividir por la escala es el RATON: el navegador da las
// pulsaciones en pixeles de pantalla, y con el lienzo al 50 % mover el raton
// cien pixeles tiene que mover la tabla doscientos en el modelo.
/// El hueco de sobra que el envoltorio deja pasada la ultima tabla, para poder
// soltar una nueva mas alla. Lo usan a la vez quien dimensiona el envoltorio y
// quien calcula el ajuste: si cada uno pusiera el suyo, «ajustar» dejaria
// fuera justo ese margen y el modelo no acabaria de caber.
const DZ_LIENZO_AIRE = 120;
const DZ_ZOOM_MIN = 0.25;
const DZ_ZOOM_MAX = 2;
let dzZoom = 1;
try {
  const g = Number(localStorage.getItem("schemir.zoom"));
  if (g >= DZ_ZOOM_MIN && g <= DZ_ZOOM_MAX) dzZoom = g;
} catch {}

/** El punto del raton en coordenadas del MODELO.
 *
 *  El rectangulo del envoltorio ya viene escalado Y desplazado, asi que restar
 *  su esquina y dividir por la escala es todo lo que hace falta: no hay que
 *  sumar el `scrollLeft` aparte, que era de donde salian la mitad de los
 *  errores de un pixel. */
function dzPunto(ev) {
  const z = document.getElementById("dz-scale");
  if (!z) return { x: ev.clientX, y: ev.clientY };
  const r = z.getBoundingClientRect();
  return { x: (ev.clientX - r.left) / dzZoom, y: (ev.clientY - r.top) / dzZoom };
}

function dzZoomAcota(k) {
  return Math.max(DZ_ZOOM_MIN, Math.min(DZ_ZOOM_MAX, k));
}

/** El tamano del contenido SIN escalar, que es en el que piensa el modelo. */
function dzLienzoTam() {
  const z = document.getElementById("dz-scale");
  let w = 0;
  let h = 0;
  if (z) {
    for (const c of z.querySelectorAll(".dz-table")) {
      w = Math.max(w, c.offsetLeft + c.offsetWidth);
      h = Math.max(h, c.offsetTop + c.offsetHeight);
    }
  }
  return { w, h };
}

/** Pone la escala y el tamano del envoltorio.
 *
 *  El envoltorio necesita alto y ancho PROPIOS porque sus hijos van en posicion
 *  absoluta: sin medidas se quedaria en cero y el lienzo no tendria por donde
 *  desplazarse. El margen de sobra es para poder soltar una tabla mas alla de
 *  la ultima que hay. */
function dzAplicaZoom() {
  const fuera = document.getElementById("dz-zoom");
  const dentro = document.getElementById("dz-scale");
  if (!fuera || !dentro) return;
  const { w, h } = dzLienzoTam();
  const ancho = w + DZ_LIENZO_AIRE;
  const alto = h + DZ_LIENZO_AIRE;
  // Dentro, coordenadas del modelo.
  dentro.style.width = ancho + "px";
  dentro.style.height = alto + "px";
  // Sin transformacion cuando esta al 100 %: una capa escalada se rasteriza
  // aparte, y no hay por que pagarlo para no escalar nada.
  dentro.style.transform = dzZoom === 1 ? "" : `scale(${dzZoom})`;
  // Fuera, lo que ocupa en pantalla: de aqui saca el lienzo cuanto desplazar.
  fuera.style.width = Math.ceil(ancho * dzZoom) + "px";
  fuera.style.height = Math.ceil(alto * dzZoom) + "px";
  // El zoom cambia si el modelo cabe o no, y de eso depende que el mapa salga.
  dzPintaMapa();
}

function dzSetZoom(k) {
  dzZoom = dzZoomAcota(Math.round(k * 100) / 100);
  try { localStorage.setItem("schemir.zoom", String(dzZoom)); } catch {}
  dzAplicaZoom();
  dzPintaZoombar();
  renderStatus();
}

/** El porcentaje de los mandos del lienzo, y apagar el boton que ya no hace
 *  nada: un `+` que se puede pulsar en el tope maximo miente. */
function dzPintaZoombar() {
  // El zoom cambia lo que cabe, asi que el recuadro del mapa cambia con el.
  dzMapaVista();
  const pct = document.getElementById("dz-zoom-pct");
  if (pct) pct.textContent = Math.round(dzZoom * 100) + "%";
  const mas = document.getElementById("dz-zoom-in");
  const menos = document.getElementById("dz-zoom-out");
  if (mas) mas.disabled = dzZoom >= DZ_ZOOM_MAX;
  if (menos) menos.disabled = dzZoom <= DZ_ZOOM_MIN;
}

// ── Moverse por un modelo grande ───────────────────────────────────────────
//
// Con ochenta tablas, el lienzo se desplazaba solo con las barras y la rueda, y
// arrastrar sobre el abria el marco de seleccion. Faltaba lo de siempre: coger
// el lienzo y moverlo, y un mapa para saber hacia donde.

/** Arrastrar el lienzo con el boton de en medio, o con espacio y el izquierdo.
 *
 *  El izquierdo a secas NO, porque ya abre el marco de seleccion y quitarselo
 *  seria cambiar algo que funciona por algo que tambien hace falta. Las dos
 *  formas que quedan son las que usa todo el mundo. */
let dzEspacio = false;
function dzArrastraLienzo(e) {
  const canvas = document.getElementById("design-canvas");
  if (!canvas) return;
  e.preventDefault();
  const x0 = e.clientX;
  const y0 = e.clientY;
  const sx = canvas.scrollLeft;
  const sy = canvas.scrollTop;
  document.body.classList.add("dz-pan");
  // El mapa se enciende mientras se mueve: es ahi donde se ve HACIA DONDE vas,
  // y si no se nota que el recuadro corre, no sirve de nada tenerlo.
  document.getElementById("dz-map")?.classList.add("moviendo");
  const mueve = (ev) => {
    canvas.scrollLeft = sx - (ev.clientX - x0);
    canvas.scrollTop = sy - (ev.clientY - y0);
    // El recuadro, aqui mismo y no esperando al evento `scroll`: asi va en el
    // mismo fotograma que la mano, en vez de un paso por detras.
    dzMapaVista();
  };
  const suelta = () => {
    document.removeEventListener("mousemove", mueve);
    document.removeEventListener("mouseup", suelta);
    document.body.classList.remove("dz-pan");
    document.getElementById("dz-map")?.classList.remove("moviendo");
  };
  document.addEventListener("mousemove", mueve);
  document.addEventListener("mouseup", suelta);
}

/** El mapa: el modelo entero encogido, con un recuadro de lo que se esta
 *  viendo. Los rectangulos se repintan solo cuando cambia el modelo; el
 *  recuadro se mueve en cada desplazamiento, que es un solo `style`. */
function dzPintaMapa() {
  const mapa = document.getElementById("dz-map");
  const dentro = document.getElementById("dz-map-inner");
  const canvas = document.getElementById("design-canvas");
  if (!mapa || !dentro || !canvas) return;

  // Se ensena cuando hay a donde ir. Un modelo que cabe entero en la pantalla
  // no necesita mapa, y uno que no cabe lo necesita sin que nadie lo pida. La
  // eleccion del usuario, si la hizo, manda sobre las dos cosas.
  let quiere;
  try { quiere = localStorage.getItem("schemir.mapa"); } catch { quiere = null; }
  const { w, h } = dzLienzoTam();
  // Se mide contra LO QUE OCUPAN LAS TABLAS, no contra `scrollWidth`: el lienzo
  // lleva siempre un margen de sobra para poder soltar una tabla mas alla de la
  // ultima, asi que por `scrollWidth` siempre habria algo que desplazar y el
  // mapa no se esconderia nunca.
  //
  // Y no basta con que se salga un poco. Un modelo de cuatro tablas se sale
  // ciento sesenta pixeles, y para eso estan la rueda y el arrastre; el mapa
  // sirve cuando NO VES LA MAYOR PARTE. A partir de vez y media ya se ve menos
  // de dos tercios, que es cuando uno empieza a no saber donde esta.
  const DE_SOBRA = 1.4;
  const hayDondeIr = w * dzZoom > canvas.clientWidth * DE_SOBRA || h * dzZoom > canvas.clientHeight * DE_SOBRA;
  mapa.hidden = quiere === null ? !hayDondeIr : quiere !== "1";
  if (mapa.hidden) return;
  if (!w || !h) { mapa.hidden = true; return; }
  // Una sola escala para los dos ejes: con una por eje el modelo saldria
  // estirado y la forma, que es lo unico que se busca aqui, dejaria de
  // parecerse a la de verdad.
  const k = Math.min((mapa.clientWidth - 8) / w, (mapa.clientHeight - 8) / h);
  dentro.dataset.k = String(k);
  dentro.style.left = Math.round((mapa.clientWidth - w * k) / 2) + "px";
  dentro.style.top = Math.round((mapa.clientHeight - h * k) / 2) + "px";
  dentro.style.width = Math.round(w * k) + "px";
  dentro.style.height = Math.round(h * k) + "px";

  const z = document.getElementById("dz-scale");
  const trozos = [];
  for (const c of z ? z.querySelectorAll(".dz-table") : []) {
    // Minimo un pixel: una tabla de una columna a escala 1:40 se quedaria en
    // medio pixel y no se veria, que es justo la que cuesta encontrar.
    trozos.push(`<i class="dz-map-t${c.classList.contains("sel") ? " sel" : ""}" style="left:${c.offsetLeft * k}px;top:${c.offsetTop * k}px;width:${Math.max(1, c.offsetWidth * k)}px;height:${Math.max(1, c.offsetHeight * k)}px"></i>`);
  }
  dentro.innerHTML = trozos.join("");
  dzMapaVista();
}

/** El recuadro de lo que se ve. Se llama en cada desplazamiento. */
function dzMapaVista() {
  const mapa = document.getElementById("dz-map");
  const dentro = document.getElementById("dz-map-inner");
  const vista = document.getElementById("dz-map-view");
  const canvas = document.getElementById("design-canvas");
  if (!mapa || mapa.hidden || !dentro || !vista || !canvas) return;
  const k = Number(dentro.dataset.k || 0);
  if (!k) return;
  const x0 = dentro.offsetLeft;
  const y0 = dentro.offsetTop;
  vista.style.left = x0 + (canvas.scrollLeft / dzZoom) * k + "px";
  vista.style.top = y0 + (canvas.scrollTop / dzZoom) * k + "px";
  vista.style.width = (canvas.clientWidth / dzZoom) * k + "px";
  vista.style.height = (canvas.clientHeight / dzZoom) * k + "px";
}

/** Lleva la vista a donde se ha pulsado en el mapa, centrada ahi. */
function dzMapaVaA(e) {
  const dentro = document.getElementById("dz-map-inner");
  const canvas = document.getElementById("design-canvas");
  if (!dentro || !canvas) return;
  const k = Number(dentro.dataset.k || 0);
  if (!k) return;
  const r = dentro.getBoundingClientRect();
  const mx = (e.clientX - r.left) / k;
  const my = (e.clientY - r.top) / k;
  canvas.scrollLeft = mx * dzZoom - canvas.clientWidth / 2;
  canvas.scrollTop = my * dzZoom - canvas.clientHeight / 2;
}

/** El lienzo solo: fuera la cabecera, los menus, la barra y el arbol.
 *
 *  Es lo que ya tenia el diagrama del comparador y le faltaba al disenador, que
 *  es donde de verdad hace falta: un modelo de ochenta tablas no cabe en la
 *  mitad de una ventana. */
function dzPantallaCompleta(on) {
  const b = document.body.classList.toggle("dz-max", on);
  // El lienzo cambia de tamano, asi que lo que cabia antes ya no es lo que cabe
  // ahora: sin esto el zoom «ajustar» se queda contando con la ventana vieja.
  dzAplicaZoom();
  dzPintaMapa();
  return b;
}

/** Mete el modelo entero en la ventana. Nunca AGRANDA: un modelo de dos tablas
 *  puesto al 300 % para «ajustarlo» no se lee mejor, se lee peor. */
function dzZoomAjustar() {
  const canvas = document.getElementById("design-canvas");
  const { w, h } = dzLienzoTam();
  if (!canvas || !w || !h) return;
  // Contra el tamano del ENVOLTORIO, aire incluido, que es lo que de verdad
  // ocupa: ajustar contra el contenido pelado deja fuera justo ese margen.
  const ancho = w + DZ_LIENZO_AIRE;
  const alto = h + DZ_LIENZO_AIRE;
  // Hacia ABAJO y no al redondeo mas cercano: redondear hacia arriba por medio
  // punto porcentual basta para que el modelo deje de caber, que es lo unico
  // que este boton promete.
  const k = Math.min(canvas.clientWidth / ancho, canvas.clientHeight / alto, 1);
  dzSetZoom(Math.floor(k * 100) / 100);
  // Y arriba a la izquierda: si cabe entero, no hay nada que buscar fuera.
  canvas.scrollTo({ left: 0, top: 0 });
}

/** Escala dejando quieto un punto de la pantalla (el raton, o el centro).
 *
 *  Sin esto, acercar desde la rueda aleja de donde estabas mirando: la esquina
 *  de arriba a la izquierda se queda fija y lo que tenias delante se va. */
function dzZoomHacia(px, py, k) {
  const canvas = document.getElementById("design-canvas");
  if (!canvas) return;
  const antes = dzZoom;
  const mx = (px + canvas.scrollLeft) / antes;
  const my = (py + canvas.scrollTop) / antes;
  dzSetZoom(k);
  canvas.scrollLeft = mx * dzZoom - px;
  canvas.scrollTop = my * dzZoom - py;
}

function dzZoomPaso(factor) {
  const canvas = document.getElementById("design-canvas");
  if (!canvas) return;
  dzZoomHacia(canvas.clientWidth / 2, canvas.clientHeight / 2, dzZoom * factor);
}

// ── Cuanto se ve de cada tabla ──────────────────────────────────────────────
// Los niveles de ERwin. Un diagrama de veinte tablas no se lee con todas las
// columnas a la vista; de lejos lo que se quiere saber es quien es quien y que
// se une con que, y para eso sobra el resto.
//
// Es una preferencia de la VENTANA y no del modelo: no viaja en el XML, porque
// el nivel al que uno mira un diagrama no es parte de lo que el diagrama dice.
const DZ_DETALLES = ["todo", "claves", "nombre"];
let dzDetalle = "todo";
try {
  const g = localStorage.getItem("schemir.detalle");
  if (DZ_DETALLES.includes(g)) dzDetalle = g;
} catch {}

function dzSetDetalle(v) {
  if (!DZ_DETALLES.includes(v)) return;
  dzDetalle = v;
  try { localStorage.setItem("schemir.detalle", v); } catch {}
  // Vuelve a pintar entero: al cambiar lo que se ve cambia el alto de las
  // tarjetas, y las lineas se trazan sobre donde ESTAN las cajas.
  renderDesigner();
}

function dzPintaDetalle() {
  const lienzo = document.getElementById("design-canvas");
  if (!lienzo) return;
  for (const d of DZ_DETALLES) lienzo.classList.toggle("det-" + d, dzDetalle === d);
}

// ── Deshacer y rehacer ──────────────────────────────────────────────────────
// La historia guarda ESTADOS enteros del modelo y no las acciones que lo
// cambiaron. Hay sesenta y pico sitios que tocan el modelo; pedirle a cada uno
// que sepa deshacerse a si mismo serian sesenta y pico oportunidades de
// olvidarse, y la que se olvide rompe la pila para todas las demas. En cambio
// TODOS pasan por `saveDesign`, asi que ahi se hace la fotografia y no hay nada
// que recordar al anadir la proxima accion.
const DZ_HIST_MAX = 60;
// Escribir un nombre guarda una vez POR TECLA. Si los cambios se pisan dentro
// de este rato, cuentan como un solo paso: deshacer letra a letra no es
// deshacer, es volver a escribir.
const DZ_HIST_JUNTA = 600;
let dzHistAtras = [];
let dzHistAlante = [];
let dzHistAhora = JSON.stringify(design);
let dzHistCuando = 0;
let dzHistParada = false;

function dzHistApunta() {
  const ahora = JSON.stringify(design);
  // Restaurar no es un paso de la historia, o deshacer se desharia a si mismo.
  if (dzHistParada || dzHistAhora === ahora) { dzHistAhora = ahora; return; }
  const t0 = Date.now();
  if (!dzHistAtras.length || t0 - dzHistCuando > DZ_HIST_JUNTA) {
    dzHistAtras.push(dzHistAhora);
    if (dzHistAtras.length > DZ_HIST_MAX) dzHistAtras.shift();
  }
  dzHistCuando = t0;
  // Cualquier cambio nuevo deja sin sentido lo que habia por delante.
  dzHistAlante.length = 0;
  dzHistAhora = ahora;
}

function dzHistRestaura(texto) {
  dzHistParada = true;
  try {
    // Pasa por `migrateDesign` como cualquier modelo que entra de fuera: un
    // estado guardado antes de anadir un campo no lo trae, y el resto del
    // programa da por hecho que esta.
    design = migrateDesign(JSON.parse(texto));
    saveDesign();
    renderDesigner();
  } finally {
    dzHistParada = false;
  }
  dzHistAhora = JSON.stringify(design);
  dzHistCuando = 0;
}

function dzPuedeDeshacer() { return dzHistAtras.length > 0; }
function dzPuedeRehacer() { return dzHistAlante.length > 0; }

function dzDeshacer() {
  if (!dzHistAtras.length) return;
  dzHistAlante.push(dzHistAhora);
  dzHistRestaura(dzHistAtras.pop());
}
function dzRehacer() {
  if (!dzHistAlante.length) return;
  dzHistAtras.push(dzHistAhora);
  dzHistRestaura(dzHistAlante.pop());
}
function dzTableById(id) { return design.tables.find((x) => x.id === id); }

/** Parte "decimal(10,2)" en sus tres piezas. */
function splitType(s) {
  const m = /^\s*([^(]+?)\s*\(\s*([^,)]*?)\s*(?:,\s*([^)]*?)\s*)?\)\s*$/.exec(String(s || ""));
  if (!m) return { type: String(s || "").trim(), a: "", b: "" };
  return { type: m[1], a: m[2] || "", b: m[3] || "" };
}

/** Compone el tipo como va en el DDL. Espejo de `format_type` del núcleo. */
function fullType(col) {
  const a = String(col.a ?? "").trim();
  const b = String(col.b ?? "").trim();
  if (a && b) return `${col.type}(${a},${b})`;
  if (a) return `${col.type}(${a})`;
  return col.type || "";
}

// ── El catálogo del motor ────────────────────────────────────────────────────

/** Trae del núcleo los tipos, las versiones y si el motor tiene esquemas. Se
 *  guarda en memoria: no cambia mientras el programa esté abierto. */
async function loadDialectInfo(dialect) {
  if (dzCache[dialect] !== undefined) return dzCache[dialect];
  let info = null;
  try {
    info = await invoke("dialect_info", { dialect });
  } catch {
    info = null; // sin catálogo: se escribe el tipo a mano
  }
  dzCache[dialect] = info;
  return info;
}

function dzFind(name) {
  if (!dz) return null;
  const n = String(name || "").trim().toLowerCase();
  return dz.types.find((ty) => ty.name.toLowerCase() === n) || null;
}

/** Nombre del motor tal como lo dice su desplegable, para no repetir las
 *  etiquetas en dos sitios. */
function dzDialectLabel(dialect) {
  const o = document.querySelector(`#design-dialect option[value="${dialect}"]`);
  return o ? o.textContent : dialect;
}

/** La versión del motor elegida como objetivo. */
function dzTarget() {
  if (!dz) return null;
  return dz.versions.find((v) => v.label === design.version) || dz.default_version;
}
function dzNewer(a, b) {
  return a.major > b.major || (a.major === b.major && a.minor > b.minor);
}

/** La versión MÍNIMA que exige el modelo, por los tipos que usa.
 *
 *  Es el mismo cálculo que `required_version` en el núcleo (que es quien lo
 *  tiene probado); se repite aquí sobre el catálogo ya descargado para no hacer
 *  una ida y vuelta al backend con cada tecla. */
function dzRequired() {
  if (!dz) return null;
  let req = dz.versions[0];
  for (const tbl of design.tables) {
    for (const col of tbl.columns) {
      const ty = dzFind(col.type);
      if (ty && dzNewer(ty.since, req)) req = ty.since;
    }
  }
  return req;
}

// ── Indices ──────────────────────────────────────────────────────────────────

/** Los indices de una tabla, creando la lista la primera vez. */
function tblIndexes(tbl) {
  if (!Array.isArray(tbl.indexes)) tbl.indexes = [];
  return tbl.indexes;
}

/** El sentido de la columna `i` del indice: `true` si va al reves.
 *
 *  `ix.desc` es una lista paralela a `ix.cols` y puede ser mas corta o no
 *  estar: lo que falte es ascendente. Igual que en el nucleo, no se miran las
 *  dos listas por separado nunca, para que no puedan descuadrarse. */
function ixDesc(ix, i) {
  return Array.isArray(ix.desc) && !!ix.desc[i];
}

/** Pone el sentido de la columna `i`, rellenando lo que falte. */
function ixSetDesc(ix, i, valor) {
  if (!Array.isArray(ix.desc)) ix.desc = [];
  while (ix.desc.length < ix.cols.length) ix.desc.push(false);
  ix.desc[i] = !!valor;
}

/** Las columnas que el indice arrastra sin indexar. Siempre una lista. */
function ixInclude(ix) {
  if (!Array.isArray(ix.include)) ix.include = [];
  return ix.include;
}

/** El nombre del indice: el suyo, o uno derivado de la tabla y sus columnas.
 *
 *  Como el de la relacion: se puede escribir, pero no hay que escribirlo. Un
 *  nombre obligatorio no aporta nada en el noventa por ciento de los indices,
 *  que son «este campo, por el que siempre busco». */
function dzIxName(tbl, ix) {
  return String(ix.name || "").trim() || `ix_${tbl.name}_${ix.cols.join("_")}`;
}

/** Saca una columna de los indices de su tabla. Al borrarla. */
/** Un texto en UNA linea: para meterlo en un comentario de SQL, donde un salto
 *  de linea se come todo lo que venga detras. */
function unaLinea(s) {
  return String(s || "").replace(/\s+/g, " ").trim();
}

/** Un literal de texto de SQL. La comilla se escapa duplicandola, que es como
 *  se hace en los cuatro motores. */
function dzLit(s) {
  return "'" + String(s ?? "").replace(/'/g, "''") + "'";
}

/** Las comprobaciones de la tabla, siempre una lista. */
function tblChecks(tbl) {
  if (!Array.isArray(tbl.checks)) tbl.checks = [];
  return tbl.checks;
}

/** El nombre con el que sale la comprobacion: el que se haya escrito, y si no
 *  uno por su sitio en la tabla.
 *
 *  Sale nombrada SIEMPRE, igual que los indices: una restriccion sin nombre la
 *  bautiza el motor con uno distinto en cada base, y entonces no hay forma de
 *  soltarla desde un script. El numero va por posicion y no por contenido
 *  porque la condicion se reescribe y el nombre no deberia cambiar con ella. */
function dzChkName(tbl, k, i) {
  return String(k.name || "").trim() || `ck_${tbl.name}_${i + 1}`;
}

function dropColFromIndexes(tbl, nombre) {
  if (!Array.isArray(tbl.indexes)) return;
  for (const ix of tbl.indexes) ix.cols = ix.cols.filter((n) => n !== nombre);
  tbl.indexes = tbl.indexes.filter((ix) => ix.cols.length);
}

/** Y la sigue cuando se renombra: el indice la nombra por su nombre, asi que
 *  sin esto quedaria apuntando a una columna que ya no se llama asi. */
function renameColInIndexes(tbl, antes, ahora) {
  if (!antes || antes === ahora || !Array.isArray(tbl.indexes)) return;
  for (const ix of tbl.indexes) ix.cols = ix.cols.map((n) => (n === antes ? ahora : n));
}

/** ¿Una lista de columnas EMPIEZA por estas otras?
 *
 *  Un indice sirve a una busqueda por (a, b) si sus primeras columnas son (a,
 *  b) en ese orden; lo que venga detras no estorba. Por eso se mira el
 *  principio y no el conjunto: un indice por (b, a) NO sirve. */
function empiezaPor(lista, cuales) {
  return cuales.length > 0 && lista.length >= cuales.length && cuales.every((n, i) => lista[i] === n);
}

/** Las filas de comprobaciones del editor de la tabla.
 *
 *  Una sola lista, de la TABLA y no de la columna, porque en SQL una
 *  comprobacion es una restriccion de la tabla aunque se escriba pegada a una
 *  columna: `alta <= baja` nombra dos y no es de ninguna de las dos. Tenerla
 *  tambien por columna seria el mismo concepto en dos sitios, y entonces habria
 *  que explicar en cual de los dos mirar. */
function buildCheckRows(tbl, pintar) {
  const caja = document.createElement("div");
  caja.className = "dz-chk-list";
  const checks = tblChecks(tbl);
  if (!checks.length) {
    const p = document.createElement("p");
    p.className = "empty";
    p.textContent = t("dz.chkNone");
    caja.appendChild(p);
    return caja;
  }
  checks.forEach((k, i) => {
    const fila = document.createElement("div");
    fila.className = "dz-chk-row";

    const nom = document.createElement("input");
    nom.type = "text";
    nom.className = "dz-chk-nm";
    nom.value = k.name;
    // El marcador enseña el nombre que saldria solo, como en los indices.
    nom.placeholder = dzChkName(tbl, k, i);
    nom.addEventListener("input", () => { k.name = nom.value; saveDesign(); renderCanvasKeepingEditor(); });

    const exp = document.createElement("input");
    exp.type = "text";
    exp.className = "dz-chk-ex";
    exp.value = k.expr;
    exp.placeholder = t("dz.chkExpr");
    exp.addEventListener("input", () => { k.expr = exp.value; saveDesign(); renderCanvasKeepingEditor(); });

    const del = document.createElement("button");
    del.type = "button";
    del.className = "dz-icon-btn dz-chk-del";
    del.textContent = "\u2715";
    del.title = t("dz.chkDel");
    del.addEventListener("click", () => {
      tbl.checks = tbl.checks.filter((y) => y !== k);
      saveDesign();
      pintar();
    });

    fila.append(nom, exp, del);
    caja.appendChild(fila);
  });
  return caja;
}

/** Las filas de indices del editor de la tabla. */
function buildIndexRows(tbl, pintar) {
  const caja = document.createElement("div");
  caja.className = "dz-ix-list";
  const indices = tblIndexes(tbl);
  if (!indices.length) {
    const p = document.createElement("p");
    p.className = "empty";
    p.textContent = t("dz.ixNone");
    caja.appendChild(p);
    return caja;
  }
  for (const ix of indices) {
    const fila = document.createElement("div");
    fila.className = "dz-ix-row";

    const nom = document.createElement("input");
    nom.type = "text";
    nom.className = "dz-ix-nm";
    nom.value = ix.name;
    // El marcador ensena el nombre que saldria solo: asi se ve que dejarlo
    // vacio no es dejarlo sin nombre.
    nom.placeholder = dzIxName(tbl, ix);
    nom.addEventListener("input", () => { ix.name = nom.value; saveDesign(); renderCanvasKeepingEditor(); });

    const uni = document.createElement("label");
    uni.className = "dz-flag";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = !!ix.unique;
    cb.addEventListener("change", () => { ix.unique = cb.checked; saveDesign(); pintar(); });
    uni.append(cb, document.createTextNode(t("dz.ixUnique")));

    const cols = document.createElement("div");
    cols.className = "dz-ix-cols";
    ix.cols.forEach((nombre, i) => {
      const sel = document.createElement("select");
      sel.className = "dz-ix-sel";
      for (const c of tbl.columns) sel.appendChild(new Option(colDisplay(c), c.name));
      sel.value = nombre;
      sel.addEventListener("change", () => { ix.cols[i] = sel.value; saveDesign(); pintar(); });

      // El sentido, pegado a su columna. Pone la PALABRA y no una flecha
      // porque en este mismo cuadro las columnas de la tabla ya usan ↑ y ↓
      // para cambiarse de sitio, y la misma flecha aqui se leeria como
      // «mover esta columna», que ademas suena a algo que podria existir.
      // ASC y DESC son justo lo que se va a generar.
      const ord = document.createElement("button");
      ord.type = "button";
      ord.className = "dz-ix-ord" + (ixDesc(ix, i) ? " baja" : "");
      ord.textContent = ixDesc(ix, i) ? "DESC" : "ASC";
      ord.title = t(ixDesc(ix, i) ? "dz.ixDesc" : "dz.ixAsc");
      ord.hidden = !dz?.index_desc;
      ord.addEventListener("click", () => {
        ixSetDesc(ix, i, !ixDesc(ix, i));
        saveDesign();
        pintar();
      });

      const x = document.createElement("button");
      x.type = "button";
      x.className = "dz-icon-btn";
      x.textContent = "\u2715";
      x.title = t("dz.ixDelCol");
      x.addEventListener("click", () => {
        ix.cols.splice(i, 1);
        // El sentido va con la columna: si no se quitara aqui, la lista
        // quedaria corrida y la siguiente columna heredaria un sentido que no
        // era suyo.
        if (Array.isArray(ix.desc)) ix.desc.splice(i, 1);
        if (!ix.cols.length) tbl.indexes = tbl.indexes.filter((y) => y !== ix);
        saveDesign();
        pintar();
      });
      const par = document.createElement("span");
      par.className = "dz-ix-par";
      par.append(sel, ord, x);
      cols.appendChild(par);
    });

    const mas = document.createElement("button");
    mas.type = "button";
    mas.className = "dz-icon-btn dz-ix-mas";
    mas.textContent = "+";
    mas.title = t("dz.ixCol");
    mas.addEventListener("click", () => {
      // La primera que todavia no este: anadir la misma dos veces no es un
      // indice de dos columnas, es un error que el motor rechaza.
      const libre = tbl.columns.find((c) => !ix.cols.includes(c.name));
      if (!libre) return;
      ix.cols.push(libre.name);
      if (Array.isArray(ix.desc)) ix.desc.push(false);
      saveDesign();
      pintar();
    });
    cols.appendChild(mas);

    const del = document.createElement("button");
    del.type = "button";
    del.className = "dz-icon-btn dz-ix-del";
    del.textContent = "\u2715";
    del.title = t("dz.ixDel");
    del.addEventListener("click", () => {
      tbl.indexes = tbl.indexes.filter((y) => y !== ix);
      saveDesign();
      pintar();
    });

    fila.append(nom, uni, cols, del);
    caja.appendChild(fila);

    // Las incluidas y el filtro van en su propia linea y solo si el motor de
    // ahora los tiene. Ofrecerlos donde no existen seria dejarte escribir algo
    // que luego no se puede generar.
    if (dz?.index_include || dz?.index_filter) {
      const extra = document.createElement("div");
      extra.className = "dz-ix-extra";

      if (dz?.index_include) {
        const et = document.createElement("span");
        et.className = "dz-ix-et";
        et.textContent = t("dz.ixInclude");
        et.title = t("dz.ixIncludeHint");
        extra.append(et);
        ixInclude(ix).forEach((nombre, i) => {
          const sel = document.createElement("select");
          sel.className = "dz-ix-sel";
          // Solo las que no esten ya en la clave: una columna no puede estar
          // en los dos sitios, y el motor lo rechaza.
          for (const c of tbl.columns) {
            if (!ix.cols.includes(c.name) || c.name === nombre) sel.appendChild(new Option(colDisplay(c), c.name));
          }
          sel.value = nombre;
          sel.addEventListener("change", () => { ix.include[i] = sel.value; saveDesign(); pintar(); });
          const x = document.createElement("button");
          x.type = "button";
          x.className = "dz-icon-btn";
          x.textContent = "\u2715";
          x.title = t("dz.ixDelCol");
          x.addEventListener("click", () => { ix.include.splice(i, 1); saveDesign(); pintar(); });
          const par = document.createElement("span");
          par.className = "dz-ix-par";
          par.append(sel, x);
          extra.appendChild(par);
        });
        const mas2 = document.createElement("button");
        mas2.type = "button";
        mas2.className = "dz-icon-btn dz-ix-mas";
        mas2.textContent = "+";
        mas2.title = t("dz.ixInclude");
        mas2.addEventListener("click", () => {
          const libre = tbl.columns.find((c) => !ix.cols.includes(c.name) && !ixInclude(ix).includes(c.name));
          if (!libre) return;
          ixInclude(ix).push(libre.name);
          saveDesign();
          pintar();
        });
        extra.appendChild(mas2);
      }

      if (dz?.index_filter) {
        const et2 = document.createElement("span");
        et2.className = "dz-ix-et";
        et2.textContent = t("dz.ixWhere");
        et2.title = t("dz.ixWhereHint");
        const f = document.createElement("input");
        f.type = "text";
        f.className = "dz-ix-filtro";
        f.value = ix.filter || "";
        f.placeholder = t("dz.ixWherePh");
        f.addEventListener("input", () => {
          const v = f.value.trim();
          // Vacio es «sin filtro», no un filtro vacio: si se guardara la
          // cadena, el indice saldria con un WHERE que no dice nada.
          if (v) ix.filter = v; else delete ix.filter;
          saveDesign();
        });
        extra.append(et2, f);
      }
      caja.appendChild(extra);
    }
  }
  return caja;
}

// ── Nomenclatura ─────────────────────────────────────────────────────────────

/** Las formas en que se puede escribir un nombre fisico.
 *
 *  La etiqueta ES el ejemplo: «snake_case» no le dice nada a casi nadie y
 *  `pedido_venta` se entiende sin explicar. */
const DZ_CASES = [
  { id: "snake", ej: "pedido_venta" },
  { id: "upper", ej: "PEDIDO_VENTA" },
  { id: "camel", ej: "pedidoVenta" },
  { id: "pascal", ej: "PedidoVenta" },
  { id: "lower", ej: "pedidoventa" },
];

/** Palabras que se caen solas la primera vez.
 *
 *  «Pedido de venta» tiene que dar `pedido_venta` sin que nadie configure
 *  nada, y para eso el `de` tiene que caerse. Van en el glosario como
 *  cualquier otra palabra —con la abreviatura vacia— en vez de en una lista
 *  aparte escondida: asi se ven, se quitan y se les anaden las de cada casa.
 *  Se siembran en el idioma de la interfaz, que es en el que se escriben los
 *  nombres de negocio. */
const DZ_STOPWORDS = {
  es: ["de", "del", "la", "el", "los", "las", "y", "en", "al"],
  en: ["of", "the", "a", "an", "and", "in", "for"],
};

/** Las reglas de nomenclatura del modelo, creandolas la primera vez. */
function dzNaming() {
  if (!design.naming || typeof design.naming !== "object") design.naming = null;
  if (!design.naming) {
    design.naming = {
      case: "snake",
      max: 0,
      words: (DZ_STOPWORDS[lang] || DZ_STOPWORDS.en).map((w) => ({ from: w, to: "" })),
    };
  }
  const n = design.naming;
  if (!DZ_CASES.some((c) => c.id === n.case)) n.case = "snake";
  n.max = Number(n.max) || 0;
  if (!Array.isArray(n.words)) n.words = [];
  return n;
}

/** Quita los acentos. Ningun motor quiere una `n` con tilde en un
 *  identificador sin comillas, y quien escribe «Año» en el modelo logico no
 *  esta pidiendo tener que entrecomillar la tabla para siempre. */
function sinAcentos(s) {
  return String(s || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "");
}

/** Parte un nombre en palabras.
 *
 *  Por los espacios y los signos, y tambien por los saltos de mayuscula, para
 *  que `PedidoVenta` y «Pedido de venta» den las mismas dos palabras: el
 *  glosario tiene que encontrarlas vengan escritas como vengan. */
function dzWords(nombre) {
  return sinAcentos(nombre)
    .replace(/([a-z0-9])([A-Z])/g, "$1 $2")
    .split(/[^A-Za-z0-9]+/)
    .filter(Boolean);
}

/** El nombre fisico que sale de uno logico.
 *
 *  Es lo que ERwin llama estandar de nomenclatura: el modelo logico se escribe
 *  en el idioma del negocio —«Pedido de venta»— y la base lo quiere en el suyo
 *  —`pedido_venta`—. Escribirlo dos veces a mano es donde aparecen las dos
 *  terceras partes de las incoherencias de un modelo grande: `cod_cliente` en
 *  una tabla y `codigocli` en la siguiente, sin que nadie lo decidiera.
 *
 *  Devuelve "" si no queda nada; quien llama se queda entonces con el nombre
 *  que ya tenia, porque un nombre vacio no es una mejora sobre ninguno. */
function dzPhysicalName(logico, naming) {
  const n = naming || dzNaming();
  const glos = new Map();
  for (const w of n.words) {
    const k = sinAcentos(w.from).trim().toLowerCase();
    if (k) glos.set(k, String(w.to || "").trim());
  }
  let palabras = [];
  for (const p of dzWords(logico)) {
    const k = p.toLowerCase();
    if (glos.has(k)) {
      const ab = glos.get(k);
      // Abreviatura vacia: la palabra se cae.
      if (ab) palabras.push(...dzWords(ab));
    } else {
      palabras.push(p);
    }
  }
  if (!palabras.length) return "";

  const baja = (p) => p.toLowerCase();
  const Pas = (p) => p.charAt(0).toUpperCase() + p.slice(1).toLowerCase();
  let out;
  switch (n.case) {
    case "upper": out = palabras.map((p) => p.toUpperCase()).join("_"); break;
    case "camel": out = palabras.map((p, i) => (i ? Pas(p) : baja(p))).join(""); break;
    case "pascal": out = palabras.map(Pas).join(""); break;
    case "lower": out = palabras.map(baja).join(""); break;
    default: out = palabras.map(baja).join("_");
  }
  // Ningun motor acepta un identificador que empiece por cifra.
  if (/^[0-9]/.test(out)) out = "_" + out;
  if (n.max > 0) out = out.slice(0, n.max);
  return out;
}

/** Que nombres cambiarian, y cuales no pueden.
 *
 *  Se calcula TODO antes de tocar nada y se ensena: renombrar la mitad del
 *  modelo es de las pocas cosas de un disenador que no se deshacen mirando el
 *  lienzo, asi que se mira antes y no despues.
 *
 *  Un nombre propuesto que coincide con otro se marca y NO se aplica. Ponerle
 *  un `2` detras seria inventar un nombre que no eligio nadie; el choque casi
 *  siempre dice que los dos nombres logicos son el mismo, y eso se arregla
 *  arriba. */
function dzNamingPlan(opts) {
  const n = dzNaming();
  const filas = [];

  if (opts.tables) {
    for (const tbl of design.tables) {
      if (!String(tbl.logical || "").trim()) continue;
      const prop = dzPhysicalName(tbl.logical, n);
      if (!prop || prop === tbl.name) continue;
      filas.push({ kind: "table", tbl, antes: tbl.name, prop, etiqueta: tblLabel(tbl) });
    }
    // El choque se mide contra como quedaria TODO: la propuesta de las que
    // cambian y el nombre de ahora de las que no.
    const cuenta = new Map();
    const clave = (tbl, nombre) => (dz?.supports_schemas ? tblSchema(tbl) + "." : "") + nombre.toLowerCase();
    for (const tbl of design.tables) {
      const f = filas.find((x) => x.kind === "table" && x.tbl === tbl);
      const k = clave(tbl, f ? f.prop : tbl.name);
      cuenta.set(k, (cuenta.get(k) || 0) + 1);
    }
    for (const f of filas) if (cuenta.get(clave(f.tbl, f.prop)) > 1) f.choca = true;
  }

  if (opts.cols) {
    for (const tbl of design.tables) {
      const mias = [];
      for (const col of tbl.columns) {
        if (!String(col.logical || "").trim()) continue;
        const prop = dzPhysicalName(col.logical, n);
        if (!prop || prop === col.name) continue;
        mias.push({ kind: "column", tbl, col, antes: col.name, prop, etiqueta: `${tblLabel(tbl)}.${col.name}` });
      }
      const cuenta = new Map();
      for (const col of tbl.columns) {
        const f = mias.find((x) => x.col === col);
        const k = (f ? f.prop : col.name).toLowerCase();
        cuenta.set(k, (cuenta.get(k) || 0) + 1);
      }
      for (const f of mias) if (cuenta.get(f.prop.toLowerCase()) > 1) f.choca = true;
      filas.push(...mias);
    }
  }

  return filas;
}

/** Aplica el plan. */
function dzNamingApply(filas) {
  let hechos = 0;
  // Los indices nombran sus columnas igual que las relaciones, asi que el
  // renombrado masivo tiene que arrastrarlos tambien.
  for (const f of filas) {
    if (f.choca || f.kind !== "column") continue;
    renameColInIndexes(f.tbl, f.antes, f.prop);
  }
  for (const f of filas) {
    if (f.choca || f.kind !== "table") continue;
    f.tbl.name = f.prop;
    hechos++;
  }
  // Las columnas de una tabla se renombran TODAS a la vez y despues se
  // arreglan sus relaciones con el mapa entero: de una en una, dos columnas
  // que se intercambian el nombre se pisarian a mitad de camino.
  const porTabla = new Map();
  for (const f of filas) {
    if (f.choca || f.kind !== "column") continue;
    if (!porTabla.has(f.tbl)) porTabla.set(f.tbl, new Map());
    porTabla.get(f.tbl).set(f.col.name, f.prop);
    f.col.name = f.prop;
    hechos++;
  }
  for (const [tbl, mapa] of porTabla) {
    for (const r of design.relations) {
      for (const p of r.cols) {
        if (r.fromTable === tbl.id && mapa.has(p.from)) p.from = mapa.get(p.from);
        if (r.toTable === tbl.id && mapa.has(p.to)) p.to = mapa.get(p.to);
      }
    }
  }
  return hechos;
}

/** El editor de la nomenclatura: las reglas, el glosario y lo que van a hacer.
 *
 *  Las tres cosas en el mismo sitio y la vista previa debajo, repintandose con
 *  cada cambio, porque una regla de nomenclatura no se entiende leyendola: se
 *  entiende viendo en que convierte los nombres que tienes delante. */
function openNamingEditor() {
  const base = dzNaming();
  // Sobre una copia: cancelar no tiene que haber cambiado ninguna regla.
  const n = { case: base.case, max: base.max, words: base.words.map((w) => ({ ...w })) };
  const scope = { tables: true, cols: true };

  const back = document.createElement("div");
  back.className = "dz-modal-back";
  const caja = document.createElement("div");
  caja.className = "dz-modal dz-nm-ed";

  const head = document.createElement("div");
  head.className = "dz-modal-head";
  head.textContent = t("dz.nmTitle");
  caja.appendChild(head);

  const body = document.createElement("div");
  body.className = "dz-modal-body";
  caja.appendChild(body);

  const previa = document.createElement("div");
  previa.className = "dz-nm-prev";
  const resumen = document.createElement("p");
  resumen.className = "dz-area-count";

  let aplicar = null;
  const pintarPrevia = () => {
    // Las reglas de la copia mandan en la vista previa sin tocar el modelo.
    const antes = design.naming;
    design.naming = n;
    let filas;
    try { filas = dzNamingPlan(scope); } finally { design.naming = antes; }

    previa.replaceChildren();
    if (!filas.length) {
      const p = document.createElement("p");
      p.className = "dz-nm-vacio";
      p.textContent = t("dz.nmNone");
      previa.appendChild(p);
    }
    for (const f of filas) {
      const fila = document.createElement("div");
      fila.className = "dz-nm-row" + (f.choca ? " choca" : "");
      const de = document.createElement("span");
      de.className = "dz-nm-de";
      de.textContent = f.etiqueta;
      const fl = document.createElement("span");
      fl.className = "dz-nm-fl";
      fl.textContent = "\u2192";
      const a = document.createElement("span");
      a.className = "dz-nm-a";
      a.textContent = f.choca ? `${f.prop} \u00b7 ${t("dz.nmClash")}` : f.prop;
      fila.append(de, fl, a);
      previa.appendChild(fila);
    }
    const n2 = filas.filter((f) => !f.choca).length;
    resumen.textContent = n2 === 1 ? t("dz.nmCount1") : t("dz.nmCount").replace("{n}", n2);
    if (aplicar) aplicar.disabled = n2 === 0;
    return filas;
  };

  // ── Las reglas ──
  const lblCase = document.createElement("label");
  const spCase = document.createElement("span");
  spCase.textContent = t("dz.nmCase");
  const selCase = document.createElement("select");
  for (const c of DZ_CASES) selCase.appendChild(new Option(c.ej, c.id));
  selCase.value = n.case;
  selCase.addEventListener("change", () => { n.case = selCase.value; pintarPrevia(); });
  lblCase.append(spCase, selCase);

  const lblMax = document.createElement("label");
  const spMax = document.createElement("span");
  spMax.textContent = t("dz.nmMax");
  const inMax = document.createElement("input");
  inMax.type = "number";
  inMax.min = "0";
  inMax.value = String(n.max || "");
  inMax.placeholder = t("dz.nmMaxNone");
  inMax.addEventListener("input", () => { n.max = Number(inMax.value) || 0; pintarPrevia(); });
  lblMax.append(spMax, inMax);

  const reglas = document.createElement("div");
  reglas.className = "dz-nm-reglas";
  reglas.append(lblCase, lblMax);

  // ── El glosario ──
  const glos = document.createElement("div");
  glos.className = "dz-nm-glos";
  const pintarGlos = () => {
    glos.replaceChildren();
    const cab = document.createElement("div");
    cab.className = "dz-nm-wrow cab";
    const c1 = document.createElement("span");
    c1.textContent = t("dz.nmFrom");
    const c2 = document.createElement("span");
    c2.textContent = t("dz.nmTo");
    cab.append(c1, c2, document.createElement("span"));
    glos.appendChild(cab);
    for (const w of n.words) {
      const fila = document.createElement("div");
      fila.className = "dz-nm-wrow";
      const a = document.createElement("input");
      a.type = "text";
      a.value = w.from;
      a.addEventListener("input", () => { w.from = a.value; pintarPrevia(); });
      const b = document.createElement("input");
      b.type = "text";
      b.value = w.to;
      b.placeholder = t("dz.nmDrop");
      b.addEventListener("input", () => { w.to = b.value; pintarPrevia(); });
      const x = document.createElement("button");
      x.type = "button";
      x.className = "dz-icon-btn";
      x.textContent = "\u2715";
      x.addEventListener("click", () => {
        n.words = n.words.filter((y) => y !== w);
        pintarGlos();
        pintarPrevia();
      });
      fila.append(a, b, x);
      glos.appendChild(fila);
    }
  };
  pintarGlos();

  const masPal = document.createElement("button");
  masPal.type = "button";
  masPal.className = "btn ghost";
  masPal.textContent = t("dz.nmAdd");
  masPal.addEventListener("click", () => {
    n.words.push({ from: "", to: "" });
    pintarGlos();
    glos.querySelector(".dz-nm-wrow:last-child input")?.focus();
  });

  const pista = document.createElement("p");
  pista.className = "dz-area-count";
  pista.textContent = t("dz.nmWordsHint");

  // ── A que se aplica ──
  const ambito = document.createElement("div");
  ambito.className = "dz-nm-ambito";
  const spAmb = document.createElement("span");
  spAmb.textContent = t("dz.nmScope");
  ambito.appendChild(spAmb);
  for (const [k, texto] of [["tables", t("dz.nmTables")], ["cols", t("dz.nmCols")]]) {
    const l = document.createElement("label");
    l.className = "dz-flag";
    const cb = document.createElement("input");
    cb.type = "checkbox";
    cb.checked = scope[k];
    cb.addEventListener("change", () => { scope[k] = cb.checked; pintarPrevia(); });
    l.append(cb, document.createTextNode(texto));
    ambito.appendChild(l);
  }

  // Los dos titulillos llevan su accion (o su cuenta) a la derecha, en la misma
  // linea: apilados, el boton se estiraba de lado a lado y parecia el titulo.
  const ttGlos = document.createElement("label");
  ttGlos.className = "dz-nm-tt";
  const spGlos = document.createElement("span");
  spGlos.textContent = t("dz.nmWords");
  ttGlos.append(spGlos, masPal);

  const ttPrev = document.createElement("label");
  ttPrev.className = "dz-nm-tt";
  const spPrev = document.createElement("span");
  spPrev.textContent = t("dz.nmPreview");
  ttPrev.append(spPrev, resumen);

  body.append(reglas, ttGlos, glos, pista, ambito, ttPrev, previa);

  // ── El pie ──
  const foot = document.createElement("div");
  foot.className = "dz-modal-foot";
  const cancelar = document.createElement("button");
  cancelar.type = "button";
  cancelar.className = "btn ghost";
  cancelar.textContent = t("btn.cancel");
  const guardar = document.createElement("button");
  guardar.type = "button";
  guardar.className = "btn ghost";
  guardar.textContent = t("dz.nmSave");
  aplicar = document.createElement("button");
  aplicar.type = "button";
  aplicar.className = "btn primary";
  aplicar.textContent = t("dz.nmApply");
  foot.append(cancelar, guardar, aplicar);
  caja.appendChild(foot);

  back.appendChild(caja);
  document.body.appendChild(back);
  pintarPrevia();

  const cerrar = () => {
    document.removeEventListener("keydown", onKey);
    back.remove();
  };
  const onKey = (e) => { if (e.key === "Escape") { e.preventDefault(); cerrar(); } };
  document.addEventListener("keydown", onKey);
  cancelar.addEventListener("click", cerrar);
  back.addEventListener("mousedown", (e) => { if (e.target === back) cerrar(); });

  const guardarReglas = () => {
    design.naming = { case: n.case, max: n.max, words: n.words.filter((w) => String(w.from).trim()) };
  };
  guardar.addEventListener("click", () => { guardarReglas(); saveDesign(); cerrar(); renderDesigner(); });
  aplicar.addEventListener("click", () => {
    guardarReglas();
    dzNamingApply(dzNamingPlan(scope));
    saveDesign();
    cerrar();
    renderDesigner();
  });
}

// ── Areas tematicas ──────────────────────────────────────────────────────────

/** El area que se esta mirando, o `null` si se mira el modelo entero.
 *
 *  Un area tematica NO es un modelo aparte ni una copia: es un RECORTE del
 *  mismo modelo. Guarda una lista de tablas y nada mas, asi que borrar un area
 *  no borra ninguna tabla y una tabla puede estar en varias a la vez. Es lo que
 *  hace falta cuando el lienzo tiene cuarenta tablas y la conversacion de hoy
 *  es sobre seis.
 *
 *  Lo que el area NO toca es el script: el SQL se genera SIEMPRE del modelo
 *  entero. Un script que dependiera de donde estas mirando seria una trampa —la
 *  foranea a una tabla que quedo fuera del recorte fallaria al ejecutarlo—, y
 *  es la misma regla que ya siguen logico y fisico: mirar no cambia lo que se
 *  escribe. */
function dzArea() {
  if (!design.area) return null;
  return (design.areas || []).find((a) => a.name === design.area) || null;
}

/** El area por su nombre. */
function dzAreaByName(nombre) {
  return (design.areas || []).find((a) => a.name === nombre) || null;
}

/** Las tablas que se ven ahora. */
function dzVisible() {
  const a = dzArea();
  return a ? design.tables.filter((tbl) => a.tables.includes(tbl.id)) : design.tables;
}

/** Las relaciones que se pueden DIBUJAR: las que tienen los dos extremos a la
 *  vista. `drawDesignEdges` ya salta las que no encuentran tarjeta, asi que el
 *  lienzo se filtra solo; esto es para contarlas. */
function dzVisibleRels() {
  const a = dzArea();
  if (!a) return design.relations;
  return design.relations.filter((r) => a.tables.includes(r.fromTable) && a.tables.includes(r.toTable));
}

/** Las que se van fuera: un extremo dentro del area y el otro no.
 *
 *  Se cuentan en la barra porque no se dibujan, y no verlas se parece
 *  demasiado a que no existan. La columna sigue marcada `(FK)` en la tarjeta
 *  —eso lo lee del modelo entero—, pero la linea no tiene a donde ir. */
function dzOutRels() {
  const a = dzArea();
  if (!a) return [];
  return design.relations.filter((r) => a.tables.includes(r.fromTable) !== a.tables.includes(r.toTable));
}

/** Las tablas de `ids` mas las que tienen una relacion directa con alguna.
 *
 *  Un salto y no todos los que se puedan dar: encadenando, en un modelo bien
 *  relacionado se acaba trayendo el modelo entero, que es justo lo que el area
 *  venia a evitar. Si hacen falta dos saltos se pulsa dos veces. */
function dzRelatedTo(ids) {
  const base = new Set(ids);
  const out = new Set(ids);
  for (const r of design.relations) {
    if (base.has(r.fromTable)) out.add(r.toTable);
    if (base.has(r.toTable)) out.add(r.fromTable);
  }
  return [...out];
}

/** La posicion de una tabla EN LA VISTA DE AHORA.
 *
 *  Cada area coloca sus tablas a su manera, como los diagramas de ERwin: en
 *  «Ventas» pones seis tablas donde se lean y en «Almacen» la misma `producto`
 *  cae en otro sitio. Con una sola posicion global, abrir un area de seis
 *  tablas dejaba la pantalla llena de huecos del sitio de las otras nueve, y
 *  entonces el recorte no servia para lo unico que sirve: leerse.
 *
 *  La primera vez que una tabla aparece en un area se cae a su posicion del
 *  modelo entero, asi que el area no empieza amontonada en una esquina sino
 *  como ya estaba, menos lo que no se ve. El TAMANO si es uno solo: lo ancha
 *  que tiene que ser una tabla para que se lean sus columnas es lo mismo en
 *  todas partes. */
function tblPos(tbl) {
  const a = dzArea();
  const p = a && a.pos[tbl.id];
  // `??` y no `||`: con `||`, una tabla en x=0 valia como «sin colocar» y
  // saltaba a 20 sola. Se veia al arrastrar una hasta el borde izquierdo, que
  // la deja justo en 0, y al alinear a la izquierda un grupo cuya tabla mas a
  // la izquierda ya estaba pegada al borde. Cero es un sitio como otro
  // cualquiera; lo que no es un sitio es `undefined`.
  return p ? { x: p.x, y: p.y } : { x: tbl.x ?? 20, y: tbl.y ?? 20 };
}

function setTblPos(tbl, x, y) {
  const a = dzArea();
  if (a) a.pos[tbl.id] = { x, y };
  else { tbl.x = x; tbl.y = y; }
}

/** Mete una tabla recien creada en el area que se esta mirando.
 *
 *  Sin esto, crear una tabla dentro de un area la hacia desaparecer en el acto:
 *  nacia fuera del recorte que tienes delante. */
function dzJoinArea(tbl) {
  const a = dzArea();
  if (a && !a.tables.includes(tbl.id)) a.tables.push(tbl.id);
}

/** Saca una tabla de todas las areas. Al borrarla del modelo. */
function dropTableFromAreas(id) {
  for (const a of design.areas || []) {
    a.tables = a.tables.filter((x) => x !== id);
    delete a.pos[id];
  }
}

/** Cambia el recorte que se mira. */
function setArea(nombre) {
  design.area = dzAreaByName(nombre) ? nombre : "";
  saveDesign();
  renderDesigner();
}

/** El desplegable de la barra: siempre dice lo que estas mirando.
 *
 *  Va en la barra y no solo en el arbol porque un area activa cambia lo que ves
 *  del modelo entero, y eso no puede quedarse escondido en un panel que se
 *  desplaza. */
function renderAreaSelect() {
  const sel = document.getElementById("design-area");
  const lbl = document.querySelector('[data-i18n="dz.area"]');
  if (!sel) return;
  // Sin areas definidas el desplegable no dice nada: no se ensena.
  const hay = (design.areas || []).length > 0;
  sel.hidden = !hay;
  if (lbl) lbl.hidden = !hay;
  if (!hay) return;
  sel.replaceChildren();
  sel.appendChild(new Option(t("dz.areaAll"), ""));
  for (const a of design.areas) sel.appendChild(new Option(a.name, a.name));
  sel.value = design.area || "";
}

/** El area: el nombre y que tablas lleva.
 *
 *  La lista entera con una casilla cada una, y no un arrastre al lienzo, porque
 *  componer un area es decidir sobre el modelo COMPLETO y ahi hace falta verlo
 *  completo. El filtro y «+ las relacionadas» son lo que convierte componerla
 *  en dos gestos en vez de quince. */
function openAreaEditor(area) {
  const nuevo = !area;
  // Sobre una copia: cancelar no tiene que haber movido nada.
  const d = nuevo
    ? { name: "", tables: [], pos: {} }
    : { name: area.name, tables: [...area.tables], pos: area.pos };
  let filtro = "";

  const back = document.createElement("div");
  back.className = "dz-modal-back";
  const caja = document.createElement("div");
  caja.className = "dz-modal dz-area-ed";

  const head = document.createElement("div");
  head.className = "dz-modal-head";
  head.textContent = nuevo ? t("dz.areaNew") : t("dz.areaTitle");
  caja.appendChild(head);

  const body = document.createElement("div");
  body.className = "dz-modal-body";
  caja.appendChild(body);

  const aviso = document.createElement("p");
  aviso.className = "dz-dom-warn";
  aviso.hidden = true;

  const lblNombre = document.createElement("label");
  const spNombre = document.createElement("span");
  spNombre.textContent = t("dz.areaName");
  const inNombre = document.createElement("input");
  inNombre.type = "text";
  inNombre.value = d.name;
  inNombre.placeholder = "Ventas";
  inNombre.addEventListener("input", () => { d.name = inNombre.value; aviso.hidden = true; });
  lblNombre.append(spNombre, inNombre);

  const barra = document.createElement("div");
  barra.className = "dz-area-bar";
  const inFiltro = document.createElement("input");
  inFiltro.type = "text";
  inFiltro.className = "dz-area-filter";
  inFiltro.placeholder = t("dz.areaFilter");
  inFiltro.addEventListener("input", () => { filtro = inFiltro.value.trim().toLowerCase(); pintarLista(); });
  const btnRel = document.createElement("button");
  btnRel.type = "button";
  btnRel.className = "btn ghost";
  btnRel.textContent = t("dz.areaRelated");
  btnRel.title = t("dz.areaRelatedHint");
  btnRel.addEventListener("click", () => { d.tables = dzRelatedTo(d.tables); pintarLista(); });
  barra.append(inFiltro, btnRel);

  const cuenta = document.createElement("p");
  cuenta.className = "dz-area-count";

  const lista = document.createElement("div");
  lista.className = "dz-area-list";

  const pintarLista = () => {
    lista.replaceChildren();
    for (const tbl of design.tables) {
      const texto = tblLabel(tbl);
      if (filtro && !texto.toLowerCase().includes(filtro)) continue;
      const fila = document.createElement("label");
      fila.className = "dz-area-row";
      const cb = document.createElement("input");
      cb.type = "checkbox";
      cb.checked = d.tables.includes(tbl.id);
      cb.addEventListener("change", () => {
        d.tables = cb.checked ? [...d.tables, tbl.id] : d.tables.filter((x) => x !== tbl.id);
        pintarCuenta();
      });
      const punto = document.createElement("span");
      punto.className = "dz-tr-dot";
      if (tbl.color) punto.dataset.color = tbl.color;
      const sp = document.createElement("span");
      sp.className = "dz-area-nm";
      sp.textContent = texto;
      fila.append(cb, punto, sp);
      lista.appendChild(fila);
    }
    pintarCuenta();
  };
  const pintarCuenta = () => {
    const n = d.tables.length;
    cuenta.textContent = n === 1 ? t("dz.stTable1") : t("dz.stTables").replace("{n}", n);
  };

  const lblLista = document.createElement("label");
  const spLista = document.createElement("span");
  spLista.textContent = t("dz.areaMembers");
  lblLista.append(spLista, barra);

  pintarLista();
  body.append(lblNombre, lblLista, lista, cuenta, aviso);

  const foot = document.createElement("div");
  foot.className = "dz-modal-foot";
  const cancelar = document.createElement("button");
  cancelar.type = "button";
  cancelar.className = "btn ghost";
  cancelar.textContent = t("btn.cancel");
  const ok = document.createElement("button");
  ok.type = "button";
  ok.className = "btn primary";
  ok.textContent = t("btn.ok");
  foot.append(cancelar, ok);
  caja.appendChild(foot);

  back.appendChild(caja);
  document.body.appendChild(back);

  const cerrar = () => {
    document.removeEventListener("keydown", onKey);
    back.remove();
  };
  const onKey = (e) => { if (e.key === "Escape") { e.preventDefault(); cerrar(); } };
  document.addEventListener("keydown", onKey);
  cancelar.addEventListener("click", cerrar);
  back.addEventListener("mousedown", (e) => { if (e.target === back) cerrar(); });

  ok.addEventListener("click", () => {
    const nombre = d.name.trim();
    if (!nombre) return;
    // El area se nombra por su nombre en el desplegable y en el XML, asi que
    // dos iguales no se podrian distinguir.
    if ((design.areas || []).some((x) => x !== area && x.name === nombre)) {
      aviso.textContent = t("dz.areaDup");
      aviso.hidden = false;
      return;
    }
    // Las posiciones propias de las tablas que salieron se van con ellas.
    const pos = {};
    for (const id of d.tables) if (d.pos[id]) pos[id] = d.pos[id];
    if (nuevo) design.areas.push({ name: nombre, tables: d.tables, pos });
    else {
      const viejo = area.name;
      Object.assign(area, { name: nombre, tables: d.tables, pos });
      if (design.area === viejo) design.area = nombre;
    }
    saveDesign();
    cerrar();
    renderDesigner();
  });

  inNombre.focus();
}

// ── Esquemas ─────────────────────────────────────────────────────────────────

/** Los esquemas que el modelo conoce: el del motor, los creados a mano y los de
 *  las tablas que ya los tienen. */
function dzSchemas() {
  const out = [];
  const add = (s) => { if (s && !out.includes(s)) out.push(s); };
  if (dz?.default_schema) add(dz.default_schema);
  (design.schemas || []).forEach(add);
  design.tables.forEach((tbl) => add(tbl.schema));
  return out;
}
/** El esquema efectivo de una tabla: el suyo, o el que el motor pone por
 *  defecto (`dbo`, `public`). */
function tblSchema(tbl) {
  return tbl.schema || dz?.default_schema || "";
}
/** ¿Se está mirando el modelo lógico?
 *
 *  Lógico y físico son el MISMO modelo visto de dos maneras, no dos modelos.
 *  Lo físico sigue siendo la identidad: las relaciones apuntan a columnas por su
 *  nombre físico y el script se escribe con él. El nombre lógico es un rótulo y
 *  nada más, así que ponerlo o quitarlo no puede romper nada. */
function dzLogical() {
  return design.view === "logical";
}

/** El nombre de la tabla en la vista de ahora.
 *
 *  Sin nombre lógico se cae al físico en vez de dejar la caja vacía: un modelo
 *  al que nunca se le han puesto nombres de negocio se ve igual en las dos
 *  vistas, que es lo menos sorprendente que puede pasar. */
function tblName(tbl) {
  return (dzLogical() && tbl.logical) || tbl.name || "";
}
function colDisplay(col) {
  return (dzLogical() && col.logical) || col.name || "";
}

/** La tabla con su esquema, SIEMPRE el nombre físico.
 *
 *  Para lo que es físico de verdad y no cambia de nombre al cambiar de vista:
 *  el diálogo de una clave foránea, que configura un objeto de la base. */
function tblPhys(tbl) {
  const s = tblSchema(tbl);
  return dz?.supports_schemas && s ? `${s}.${tbl.name}` : tbl.name;
}

/** Cómo se nombra la tabla al MOSTRARLA. El SQL no pasa por aquí: lo escribe
 *  `qt` con el nombre físico, que es el único que entiende el motor.
 *
 *  En lógico no lleva esquema: un esquema es una carpeta de la base de datos y
 *  no significa nada en un modelo de negocio. */
function tblLabel(tbl) {
  if (dzLogical()) return tblName(tbl);
  return tblPhys(tbl);
}

// ── Un diálogo propio con campos ─────────────────────────────────────────────

/** El diálogo nativo de Tauri solo sabe preguntar sí/no, y aquí hace falta
 *  pedir un nombre y unos desplegables. Devuelve los valores, o `null` si se
 *  canceló. */
function askFields(title, fields) {
  return new Promise((resolve) => {
    const back = document.createElement("div");
    back.className = "dz-modal-back";
    const card = document.createElement("div");
    card.className = "dz-modal";

    const head = document.createElement("div");
    head.className = "dz-modal-head";
    head.textContent = title;
    card.appendChild(head);

    const body = document.createElement("div");
    body.className = "dz-modal-body";
    const inputs = {};
    for (const f of fields) {
      const lbl = document.createElement("label");
      const span = document.createElement("span");
      span.textContent = f.label;
      lbl.appendChild(span);
      let el;
      if (f.type === "select") {
        el = document.createElement("select");
        for (const o of f.options) {
          const value = typeof o === "object" ? o.value : o;
          const text = typeof o === "object" ? o.label : o;
          el.appendChild(new Option(text, value));
        }
        el.value = f.value ?? "";
      } else {
        el = document.createElement("input");
        el.type = "text";
        el.value = f.value ?? "";
        if (f.placeholder) el.placeholder = f.placeholder;
      }
      inputs[f.key] = el;
      lbl.appendChild(el);
      body.appendChild(lbl);
    }
    card.appendChild(body);

    const foot = document.createElement("div");
    foot.className = "dz-modal-foot";
    const cancel = document.createElement("button");
    cancel.type = "button";
    cancel.className = "btn ghost";
    cancel.textContent = t("btn.cancel");
    const ok = document.createElement("button");
    ok.type = "button";
    ok.className = "btn primary";
    ok.textContent = t("btn.ok");
    foot.append(cancel, ok);
    card.appendChild(foot);

    back.appendChild(card);
    document.body.appendChild(back);

    const values = () => {
      const out = {};
      for (const [k, el] of Object.entries(inputs)) out[k] = el.value;
      return out;
    };
    const close = (val) => {
      document.removeEventListener("keydown", onKey);
      back.remove();
      resolve(val);
    };
    const onKey = (e) => {
      if (e.key === "Escape") { e.preventDefault(); close(null); }
      else if (e.key === "Enter" && e.target.tagName !== "SELECT") { e.preventDefault(); close(values()); }
    };
    cancel.addEventListener("click", () => close(null));
    ok.addEventListener("click", () => close(values()));
    back.addEventListener("mousedown", (e) => { if (e.target === back) close(null); });
    document.addEventListener("keydown", onKey);

    const first = Object.values(inputs)[0];
    if (first) { first.focus(); if (first.select) first.select(); }
  });
}

// ── Pintar el diseñador ──────────────────────────────────────────────────────

async function showDesigner(on) {
  // El modo diseño se queda con la ventana entera: árbol, lienzo y barra de
  // estado, como ERwin. El modo comparar sigue siendo una página que se
  // desplaza, que es lo que le va a un informe que se lee de arriba abajo.
  document.body.classList.toggle("dz-full", on);
  document.querySelector(".stepper").hidden = on;
  document.getElementById("designer").hidden = !on;
  document.getElementById("mode-compare").classList.toggle("active", !on);
  document.getElementById("mode-design").classList.toggle("active", on);
  if (on) {
    document.getElementById("step-connection").hidden = true;
    document.getElementById("step-comparison").hidden = true;
    await applyDialect(design.dialect || DZ_DIALECT_DEFAULT);
  } else {
    goToStep(activeStep || "connection");
  }
  window.scrollTo(0, 0);
}

/** Cambia de motor: trae su catálogo, rellena los desplegables del dialecto y
 *  de la versión, y vuelve a pintar. */
async function applyDialect(dialect) {
  design.dialect = dialect;
  dz = await loadDialectInfo(dialect);
  const dsel = document.getElementById("design-dialect");
  if (dsel) dsel.value = dialect;
  fillVersionSelect();
  saveDesign();
  renderDesigner();
}

function fillVersionSelect() {
  const sel = document.getElementById("design-version");
  if (!sel) return;
  if (!dz) { sel.innerHTML = ""; sel.disabled = true; return; }
  sel.disabled = false;
  sel.replaceChildren(...dz.versions.map((v) => new Option(v.label, v.label)));
  const target = dzTarget();
  sel.value = target.label;
  design.version = target.label;
}

/** Quita el generador que el motor no podría aplicar a ese tipo.
 *
 *  Se hace ANTES de pintar: si se dejaba para cuando el editor rehacía sus
 *  filas, la tarjeta ya estaba dibujada y se quedaba anunciando un
 *  NEWSEQUENTIALID sobre un varchar —algo que el motor rechazaría— hasta el
 *  siguiente repintado. También limpia los modelos que llegan de un XML con
 *  una combinación que este motor no admite. */
function normalizeAuto() {
  if (!dz) return;
  let cambio = false;
  for (const tbl of design.tables) {
    for (const c of tbl.columns) {
      if (!c.auto) continue;
      const base = String(c.type || "").toLowerCase();
      const esDe = (lista) => (lista || []).some((n) => n.toLowerCase() === base);
      const vale =
        c.auto === "identity" ? esDe(dz.identity_types)
        : c.auto === "uuid" ? esDe(dz.uuid_types) && !!dz.uuid_default
        // Una calculada no depende del tipo: su valor lo da la expresion, y
        // una expresion puede devolver cualquier cosa. Los cuatro motores la
        // admiten sobre cualquier columna.
        : esCalc(c.auto) ? true
        : false;
      if (!vale) { c.auto = ""; cambio = true; }
    }
  }
  if (cambio) saveDesign();
}

/** El dominio por su nombre, o `null`. */
function dzDomain(nombre) {
  if (!nombre) return null;
  return (design.domains || []).find((d) => d.name === nombre) || null;
}

/** Copia a cada columna el tipo de su dominio.
 *
 *  El dominio es el dueño del tipo y la columna guarda una copia, que esta
 *  pasada refresca antes de que nadie la lea —igual que `normalizeAuto`—. Se
 *  hace así, y no resolviendo al vuelo, porque `col.type` lo leen el exportador
 *  de SQL, el de Prisma, el cálculo de la versión mínima y la tarjeta: dejar la
 *  copia siempre al día cuesta una pasada y no obliga a acordarse del dominio
 *  en cada uno de esos sitios.
 *
 *  Un dominio que ya no existe no borra nada: la columna se queda con el tipo
 *  que tiene y solo pierde el vínculo. Quitar un dominio es ordenar, no tirar
 *  trabajo. */
function applyDomains() {
  let cambio = false;
  for (const tbl of design.tables) {
    for (const c of tbl.columns) {
      if (!c.domain) continue;
      const d = dzDomain(c.domain);
      if (!d) { c.domain = ""; cambio = true; continue; }
      if (c.type !== d.type || c.a !== d.a || c.b !== d.b || c.auto !== d.auto || c.def !== (d.def || "")) {
        c.type = d.type;
        c.a = d.a;
        c.b = d.b;
        c.auto = d.auto;
        // El valor por defecto viaja con el tipo: un dominio «Dinero» que es
        // `decimal(18,2)` y empieza en 0 lo es entero, y partirlo obligaria a
        // repetir el 0 en cada columna que lo use.
        c.def = d.def || "";
        cambio = true;
      }
    }
  }
  if (cambio) saveDesign();
}

/** Cuántas columnas usan un dominio. */
function dzDomainUses(nombre) {
  let n = 0;
  for (const tbl of design.tables) for (const c of tbl.columns) if (c.domain === nombre) n++;
  return n;
}

/** El dominio como se lee de un vistazo: `Codigo · varchar(500)`. */
/** La regla de un dominio escrita para UNA columna.
 *
 *  Dentro del dominio la columna se llama `VALUE`, que es la palabra que usa
 *  PostgreSQL en su `CREATE DOMAIN ... CHECK (VALUE > 0)`. No es un invento de
 *  aqui: es la convencion del unico motor de los cuatro que tiene dominios de
 *  verdad, y asi la regla se puede copiar tal cual en los dos sentidos.
 *
 *  Se sustituye como PALABRA ENTERA y saltando lo que va entre comillas, para
 *  que un `CHECK (VALUE IN ('VALUE','OTRO'))` cambie el primero y deje el
 *  literal en paz. */
function dzDomCheckFor(expr, columna) {
  const txt = String(expr || "");
  let out = "";
  let i = 0;
  while (i < txt.length) {
    const c = txt[i];
    if (c === "'" || c === '"') {
      // Un literal o un identificador entrecomillado: se copia entero.
      const cierre = c;
      let j = i + 1;
      while (j < txt.length) {
        if (txt[j] === cierre) {
          if (txt[j + 1] === cierre) { j += 2; continue; } // comilla duplicada
          j++;
          break;
        }
        j++;
      }
      out += txt.slice(i, j);
      i = j;
      continue;
    }
    if (/[A-Za-z_]/.test(c)) {
      let j = i;
      while (j < txt.length && /[A-Za-z0-9_]/.test(txt[j])) j++;
      const pal = txt.slice(i, j);
      out += pal.toUpperCase() === "VALUE" ? columna : pal;
      i = j;
      continue;
    }
    out += c;
    i++;
  }
  return out;
}

/** Las comprobaciones que las COLUMNAS heredan de su dominio, ya escritas con
 *  el nombre de cada columna.
 *
 *  No se copian dentro de `tbl.checks` a proposito. El tipo y el valor por
 *  defecto si se copian —son propiedades de la columna y el motor los quiere
 *  ahi—, pero una comprobacion es un objeto aparte con su nombre: copiada,
 *  quedarian N copias editables de una regla que existe para estar escrita UNA
 *  vez, y cambiar el dominio dejaria las viejas sueltas por el modelo. Se
 *  derivan cada vez que se necesitan, que es lo que mantiene el dominio como
 *  el unico sitio donde esta la regla.
 *
 *  El nombre lleva la columna y no un numero para que no choque con las
 *  comprobaciones que se escriben a mano, que van numeradas. */
function dzDomChecks(tbl, quoteName) {
  const out = [];
  for (const c of tbl.columns || []) {
    if (!c.domain) continue;
    const d = dzDomain(c.domain);
    const expr = String(d?.check || "").trim();
    if (!expr) continue;
    out.push({
      name: `ck_${tbl.name}_${c.name}`,
      expr: dzDomCheckFor(expr, quoteName ? quoteName(c.name) : c.name),
      domain: c.domain,
      column: c.name,
    });
  }
  return out;
}

function dzDomainLabel(d) {
  const tipo = fullType(d)
    + (d.auto && dz ? " " + dzAutoLabel(d.auto) : "")
    + (!d.auto && String(d.def || "").trim() ? " DEFAULT " + String(d.def).trim() : "")
    // Que lleva regla se dice, pero no CUAL: el rotulo del arbol es una linea
    // y una condicion larga lo partiria.
    + (String(d.check || "").trim() ? " \u00b7 CHECK" : "");
  return tipo ? `${d.name} \u00b7 ${tipo}` : d.name;
}

/** Mientras se escribe en el editor NO hay que rehacer sus filas: rehacerlas
 *  destruye el input donde está el cursor y se pierde lo tecleado. */
let dzKeepEditorRows = false;

/** Repinta el diagrama dejando el editor como está.
 *
 *  Al teclear el nombre de una columna hay que repintar la tarjeta —si no, el
 *  diagrama se queda con el nombre viejo, que es justo lo que pasaba— pero no
 *  las filas del diálogo, porque el cursor está en una de ellas. */
function renderCanvasKeepingEditor() {
  dzKeepEditorRows = true;
  try { renderDesigner(); } finally { dzKeepEditorRows = false; }
}

function renderDesigner() {
  const canvas = document.getElementById("design-canvas");
  if (!canvas) return;
  // Antes que `normalizeAuto`: esa valida el generador contra el tipo, y el
  // tipo puede acabar de llegar del dominio.
  applyDomains();
  normalizeAuto();
  canvas.innerHTML = "";
  // El nivel de detalle va ANTES de las tarjetas: el alto de una tarjeta
  // depende de cuantas filas se vean, y `drawDesignEdges` traza sobre el alto
  // que tengan ya puestas en el lienzo.
  dzPintaDetalle();
  // El lienzo ensena el recorte que se mira. Las lineas se filtran solas:
  // `drawDesignEdges` salta la relacion que no encuentra las dos tarjetas.
  const aVista = dzVisible();
  const vacio = document.getElementById("design-empty");
  vacio.hidden = aVista.length > 0;
  // Un area vacia no es un modelo vacio, y decirle «anade una tabla para
  // empezar tu modelo» a quien ya tiene cuarenta es confundirle.
  vacio.textContent = t(dzArea() ? "dz.areaEmpty" : "dz.empty");

  // Todo lo que se escala va dentro del envoltorio; el lienzo de fuera se
  // queda con el desplazamiento, que no se escala.
  const fuera = document.createElement("div");
  fuera.className = "dz-zoom";
  fuera.id = "dz-zoom";
  const zona = document.createElement("div");
  zona.className = "dz-scale";
  zona.id = "dz-scale";
  fuera.appendChild(zona);
  canvas.appendChild(fuera);

  const svg = document.createElementNS(SVGNS, "svg");
  svg.setAttribute("class", "dz-edges");
  svg.id = "dz-edges";
  // Las líneas no deben robar el ratón: al soltar una relación hay que saber
  // sobre qué TABLA se soltó, y para eso el punto tiene que ver la tarjeta.
  svg.setAttribute("pointer-events", "none");
  zona.appendChild(svg);

  for (const tbl of aVista) zona.appendChild(buildDesignCard(tbl));
  // La escala va ANTES de las lineas: el SVG se dimensiona con el envoltorio.
  dzAplicaZoom();
  drawDesignEdges();
  renderTree();
  renderPalette();
  renderViewToggle();
  renderAreaSelect();
  renderStatus();
  renderVersionNote();
  // Si el editor de una tabla está abierto, sus filas se rehacen también: si no,
  // cambiar ahí un tipo dejaría a la vista los controles del tipo anterior.
  if (dzEditorRefresh && !dzKeepEditorRows) dzEditorRefresh();
  // Los esquemas solo se muestran donde existen: en MySQL el esquema ES la base
  // de datos y en SQLite no hay ninguno. Y en la vista lógica tampoco: un
  // esquema es una carpeta de la base y no significa nada en un modelo de
  // negocio. Esta pasada va al final y pisa lo que pusieran las tarjetas, así
  // que la condición tiene que estar entera aquí.
  const verSchemas = !!dz?.supports_schemas && !dzLogical();
  document.querySelectorAll(".dz-schema-only").forEach((el) => { el.hidden = !verSchemas; });

  // El mapa, al final: necesita las tarjetas ya puestas para medirlas.
  dzPintaMapa();
}

/** La línea que dice qué versión exige el modelo, y avisa si es más nueva que
 *  la elegida. */
function renderVersionNote() {
  const el = document.getElementById("dz-req");
  if (!el) return;
  const req = dzRequired();
  const target = dzTarget();
  if (!req || !design.tables.length) { el.textContent = ""; el.className = "script-info"; return; }
  const motor = dzDialectLabel(design.dialect);
  if (target && dzNewer(req, target)) {
    el.textContent = t("dz.versionTooOld").replace("{m}", motor).replace("{r}", req.label).replace("{v}", target.label);
    el.className = "script-info dz-warn-text";
  } else {
    el.textContent = t("dz.versionNeeds").replace("{m}", motor).replace("{r}", req.label);
    el.className = "script-info";
  }
}

function flagLabel(text, checked, onChange) {
  const lbl = document.createElement("label");
  lbl.className = "dz-flag";
  lbl.title = text;
  const cb = document.createElement("input");
  cb.type = "checkbox";
  cb.checked = !!checked;
  cb.addEventListener("change", () => onChange(cb.checked));
  lbl.append(cb, document.createTextNode(text));
  return lbl;
}

/** La celda del tipo: el desplegable con los tipos del motor y, según el tipo
 *  elegido, la longitud o las dos cifras de precisión y escala. */
function buildTypeCell(col) {
  const wrap = document.createElement("span");
  wrap.className = "dz-type";

  // Sin catálogo: texto libre, para no quedarse sin diseñador.
  if (!dz) {
    const free = document.createElement("input");
    free.type = "text";
    free.className = "dz-c-type";
    free.value = fullType(col);
    free.placeholder = t("dz.colType");
    free.addEventListener("input", () => { Object.assign(col, splitType(free.value)); saveDesign(); });
    wrap.appendChild(free);
    return wrap;
  }

  const sel = document.createElement("select");
  sel.className = "dz-c-sel";
  // Los dominios van los primeros: un dominio es una respuesta a «¿de qué tipo
  // es esta columna?», igual que `varchar`, y prefiriendo el dominio cuando lo
  // hay es como se evita repetir `varchar(500)` treinta veces.
  if ((design.domains || []).length) {
    const g = document.createElement("optgroup");
    g.label = t("dz.domains");
    for (const d of design.domains) g.appendChild(new Option(d.name, "__dom__" + d.name));
    sel.appendChild(g);
  }
  const groups = new Map();
  for (const ty of dz.types) {
    let g = groups.get(ty.category);
    if (!g) {
      g = document.createElement("optgroup");
      g.label = t("dz.cat." + ty.category);
      groups.set(ty.category, g);
      sel.appendChild(g);
    }
    const o = new Option(ty.deprecated ? ty.name + " ⚠" : ty.name, ty.name);
    if (ty.deprecated) o.title = t("dz.deprecated").replace("{x}", ty.instead || "");
    g.appendChild(o);
  }
  const known = dzFind(col.type);
  // Un tipo escrito a mano (o de otro motor) no se pierde al abrir el modelo.
  sel.appendChild(new Option(t("dz.typeOther"), "__other__"));
  sel.value = col.domain ? "__dom__" + col.domain : known ? known.name : "__other__";

  const other = document.createElement("input");
  other.type = "text";
  other.className = "dz-arg dz-other";
  other.value = known ? "" : col.type || "";
  other.placeholder = t("dz.colType");

  const argA = document.createElement("input");
  argA.type = "text";
  argA.className = "dz-arg";
  argA.value = col.a ?? "";
  const comma = document.createElement("span");
  comma.className = "dz-comma";
  comma.textContent = ",";
  const argB = document.createElement("input");
  argB.type = "text";
  argB.className = "dz-arg";
  argB.value = col.b ?? "";

  // `MAX` de SQL Server: es una palabra, no un número, así que va en su propia
  // casilla en vez de pedir que se escriba dentro del campo de la longitud.
  const maxWrap = document.createElement("label");
  maxWrap.className = "dz-flag dz-max";
  maxWrap.title = t("dz.maxHint");
  const maxCb = document.createElement("input");
  maxCb.type = "checkbox";
  maxWrap.append(maxCb, document.createTextNode("MAX"));

  const refresh = () => {
    // Con dominio no hay cifras que tocar aquí: las pone él, y editarlas en la
    // columna haría que el dominio dejara de significar nada.
    if (col.domain) {
      other.hidden = true;
      argA.hidden = true;
      comma.hidden = true;
      argB.hidden = true;
      maxWrap.hidden = true;
      sel.classList.remove("dz-warn");
      sel.title = dzDomainLabel(dzDomain(col.domain) || { name: col.domain });
      return;
    }
    const ty = dzFind(col.type);
    const kind = ty ? ty.args.kind : "plain";
    const two = kind === "precision_scale";
    const one = kind === "length" || kind === "precision";
    const esMax = String(col.a).toLowerCase() === "max";

    other.hidden = !!ty;
    argA.hidden = !(one || two) || esMax;
    comma.hidden = !two;
    argB.hidden = !two;
    maxWrap.hidden = !(ty && kind === "length" && ty.args.supports_max);
    maxCb.checked = esMax;

    // Avisos: el tipo pide una versión más nueva que la elegida, o la cifra se
    // pasa de lo que el motor admite. Se avisa, no se impide: puede ser un
    // modelo pensado para otra versión.
    const target = dzTarget();
    const viejo = ty && target && dzNewer(ty.since, target);
    sel.classList.toggle("dz-warn", !!viejo);
    sel.title = viejo
      ? t("dz.needsVersion").replace("{x}", ty.name).replace("{v}", ty.since.label)
      : ty && ty.deprecated
        ? t("dz.deprecated").replace("{x}", ty.instead || "")
        : "";

    const limite = ty && kind === "length" ? ty.args.max : ty && kind === "precision" ? ty.args.max : ty && two ? ty.args.max_precision : 0;
    const pasado = !esMax && limite > 0 && Number(col.a) > limite;
    argA.classList.toggle("dz-warn", !!pasado);
    argA.title = pasado ? t("dz.overMax").replace("{n}", String(limite)) : "";
    if (ty && two) {
      argA.placeholder = t("dz.precision");
      argB.placeholder = t("dz.scale");
    } else if (ty && one) {
      argA.placeholder = kind === "length" ? t("dz.length") : t("dz.precision");
    }
  };

  sel.addEventListener("change", () => {
    if (sel.value.startsWith("__dom__")) {
      col.domain = sel.value.slice(7);
      // El tipo lo copia `applyDomains` al repintar.
    } else if (sel.value === "__other__") {
      col.domain = "";
      col.type = other.value.trim();
      col.a = "";
      col.b = "";
    } else {
      col.domain = "";
      col.type = sel.value;
      // Al elegir el tipo se proponen sus cifras habituales (varchar(50),
      // decimal(18,0)), que es lo que hace ERwin y ahorra escribirlas.
      const a = dzFind(col.type).args;
      if (a.kind === "length") { col.a = String(a.default || ""); col.b = ""; }
      else if (a.kind === "precision") { col.a = a.optional ? "" : String(a.default); col.b = ""; }
      else if (a.kind === "precision_scale") { col.a = String(a.precision); col.b = String(a.scale); }
      else { col.a = ""; col.b = ""; }
    }
    saveDesign();
    renderDesigner();
  });
  other.addEventListener("input", () => { col.type = other.value.trim(); saveDesign(); });
  argA.addEventListener("input", () => { col.a = argA.value; saveDesign(); refresh(); });
  argB.addEventListener("input", () => { col.b = argB.value; saveDesign(); refresh(); });
  maxCb.addEventListener("change", () => {
    const ty = dzFind(col.type);
    col.a = maxCb.checked ? "max" : String(ty?.args?.default ?? "");
    saveDesign();
    renderDesigner();
  });

  wrap.append(sel, other, argA, comma, argB, maxWrap);
  refresh();
  return wrap;
}

/** El nombre que ESE motor le da a lo que rellena la columna solo.
 *
 *  Nada de rotular «uuid» en SQL Server, donde eso no existe: ahí se llama
 *  NEWSEQUENTIALID() y va sobre `uniqueidentifier`. El rótulo sale del propio
 *  catálogo del motor —de la cláusula que se va a emitir— así que no hay una
 *  lista de nombres que mantener aparte ni que se pueda quedar vieja. */
function dzAutoLabel(cual) {
  if (!dz) return "";
  if (esCalc(cual)) return cual === "calcStored" ? t("dz.autoCalcStoredL") : t("dz.autoCalcL");
  if (cual === "identity") {
    // "IDENTITY(1,1)" y "GENERATED BY DEFAULT AS IDENTITY" se quedan en IDENTITY;
    // "AUTO_INCREMENT" y "AUTOINCREMENT" se quedan como están.
    const s = String(dz.identity_suffix || "").split("(")[0].trim();
    return s.split(/\s+/).pop() || "";
  }
  // "(UUID())" de MySQL viene con el paréntesis del DEFAULT puesto.
  return String(dz.uuid_default || "").replace(/^\(+/, "").split("(")[0].trim();
}

/** Si ese modo es «la calcula el motor».
 *
 *  Son dos y no uno porque guardarla o no es una decision de verdad: guardada
 *  ocupa sitio en la tabla y se puede indexar, sin guardar no ocupa nada y
 *  cuesta en cada lectura. Dos opciones en el mismo desplegable y no una
 *  casilla aparte, que la fila de la rejilla ya va justa de ancho. */
function esCalc(modo) {
  return modo === "calc" || modo === "calcStored";
}

/** Cómo se llama en este motor lo de guardar el resultado. */
function dzCalcKeyword(modo) {
  if (modo !== "calcStored") return "";
  // SQL Server lo llama PERSISTED; los otros tres, STORED. En PostgreSQL no es
  // una opcion: alli SIEMPRE se guarda, asi que la palabra sale igual.
  return design.dialect === "sqlserver" ? "PERSISTED" : "STORED";
}

/** La cláusula entera, para el tooltip: ahí sí cabe. */
function dzAutoClause(cual) {
  if (!dz) return "";
  if (esCalc(cual)) {
    const p = dzCalcKeyword(cual);
    // En SQL Server no lleva el GENERATED ALWAYS: alli se escribe `AS (...)`
    // a secas, y poner el tipo delante es un error de sintaxis.
    const base = design.dialect === "sqlserver" ? "AS (\u2026)" : "GENERATED ALWAYS AS (\u2026)";
    return p ? base + " " + p : base;
  }
  return cual === "identity" ? dz.identity_suffix : "DEFAULT " + dz.uuid_default;
}

/** El control del valor que pone el motor por su cuenta.
 *
 *  Solo aparece cuando el motor sabe rellenar ESE tipo: el contador va sobre
 *  enteros y el identificador único sobre el tipo uuid del motor. Si el tipo no
 *  admite ninguno no se muestra nada, que es más honesto que ofrecer algo que
 *  el motor rechazaría. */
function buildAutoCell(col) {
  const wrap = document.createElement("span");
  wrap.className = "dz-auto";
  if (!dz) return wrap;
  // Con dominio, el generador es suyo: se cambia en el dominio y lo siguen
  // todas sus columnas, que es justo para lo que sirve.
  if (col.domain) return wrap;

  const base = String(col.type || "").toLowerCase();
  const esDe = (lista) => (lista || []).some((n) => n.toLowerCase() === base);
  const puedeContador = esDe(dz.identity_types);
  const puedeUuid = esDe(dz.uuid_types) && !!dz.uuid_default;

  // Antes, sin contador ni uuid, no se mostraba nada. Ahora el desplegable sale
  // siempre: la calculada no depende del tipo, asi que un `varchar` tambien
  // tiene algo que elegir aqui.

  const sel = document.createElement("select");
  sel.className = "dz-auto-sel";
  sel.appendChild(new Option("\u2014", ""));
  if (puedeContador) {
    const o = new Option(dzAutoLabel("identity"), "identity");
    o.title = t("dz.autoId") + " · " + dzAutoClause("identity");
    sel.appendChild(o);
  }
  if (puedeUuid) {
    const o = new Option(dzAutoLabel("uuid"), "uuid");
    o.title = t("dz.autoUuid") + " · " + dzAutoClause("uuid");
    sel.appendChild(o);
  }
  for (const modo of ["calc", "calcStored"]) {
    // En PostgreSQL no hay virtuales: alli la calculada SIEMPRE se guarda, asi
    // que ofrecer las dos seria ofrecer una que el motor no sabe hacer.
    if (modo === "calc" && design.dialect === "postgres") continue;
    const o = new Option(dzAutoLabel(modo), modo);
    o.title = t("dz.autoCalc") + " · " + dzAutoClause(modo);
    sel.appendChild(o);
  }
  const valido = [...sel.options].some((o) => o.value === col.auto);
  if (!valido && col.auto) { col.auto = ""; saveDesign(); }
  sel.value = col.auto || "";
  sel.title = col.auto
    ? t(esCalc(col.auto) ? "dz.autoCalc" : col.auto === "identity" ? "dz.autoId" : "dz.autoUuid")
      + " · " + dzAutoClause(col.auto)
    : t("dz.autoHint");
  sel.addEventListener("change", () => { col.auto = sel.value; saveDesign(); renderDesigner(); });
  wrap.appendChild(sel);
  return wrap;
}

/** La definicion de la columna: qué guarda, en palabras.
 *
 *  Una pista mas de la rejilla, y en las DOS vistas. Es lo unico del editor que
 *  no es ni de negocio ni del motor sino de las dos: en logico explica el
 *  concepto y en fisico viaja al comentario de la base, que es donde va a
 *  buscarlo quien abra la tabla dentro de un año sin tener el modelo delante.
 *  De una linea, porque es una pista de una rejilla y porque un comentario de
 *  columna de verdad es una frase; la definicion larga, la de parrafo, es la de
 *  la TABLA y esa tiene su propio recuadro. */
function buildNoteCell(col) {
  const wrap = document.createElement("span");
  wrap.className = "dz-note";
  const inp = document.createElement("input");
  inp.type = "text";
  inp.value = col.note || "";
  inp.placeholder = t("dz.noteCol");
  inp.addEventListener("input", () => { col.note = inp.value; saveDesign(); renderCanvasKeepingEditor(); });
  wrap.appendChild(inp);
  return wrap;
}

/** El valor por defecto de la columna: lo que el motor escribe cuando la fila
 *  llega sin ese dato.
 *
 *  Se escribe TAL CUAL va al SQL —`0`, `'A'`, `GETDATE()`—, como el tipo libre.
 *  Traducirlo seria inventar un dialecto propio: la funcion que da la fecha de
 *  hoy se llama distinto en los cuatro motores y no hay forma de adivinar cual
 *  se queria. Lo que si se mira es que el valor tenga UN solo dueño, y por eso
 *  hay dos casos en los que la casilla no se deja escribir: una columna con
 *  generador —el contador y el uuid ponen ellos el valor— y una con dominio,
 *  donde el valor por defecto es del dominio y lo siguen todas sus columnas,
 *  igual que el tipo. En los dos la casilla enseña lo que va a salir, porque
 *  vaciarla del todo se leeria como que no sale nada. */
function buildDefaultCell(col) {
  const wrap = document.createElement("span");
  wrap.className = "dz-def";
  const inp = document.createElement("input");
  inp.type = "text";

  if (col.domain) {
    const d = dzDomain(col.domain);
    inp.value = d ? d.def || "" : "";
    inp.readOnly = true;
    inp.title = t("dz.defDomain");
  } else if (esCalc(col.auto)) {
    // La misma casilla, otro contenido: aqui no se escribe un valor sino la
    // expresion de la que sale. Comparten sitio porque son la respuesta a la
    // misma pregunta —de donde viene el valor— y la rejilla no da para dos
    // columnas que nunca se usan a la vez.
    wrap.classList.add("dz-def-calc");
    inp.value = col.calc || "";
    inp.placeholder = t("dz.calcEg");
    inp.title = t("dz.calcHint");
    inp.addEventListener("input", () => { col.calc = inp.value; saveDesign(); renderCanvasKeepingEditor(); });
  } else if (col.auto) {
    inp.value = "";
    inp.readOnly = true;
    inp.placeholder = dz ? dzAutoClause(col.auto) : "";
    inp.title = t("dz.defAuto");
  } else {
    inp.value = col.def || "";
    inp.placeholder = t("dz.defEg");
    inp.title = t("dz.defHint");
    // Sin rehacer las filas: escribir aqui no cambia que controles tiene nadie,
    // y rehacerlas le quitaria el foco a la casilla en cada tecla.
    inp.addEventListener("input", () => { col.def = inp.value; saveDesign(); renderCanvasKeepingEditor(); });
  }
  wrap.appendChild(inp);
  return wrap;
}

/** Renombrar una columna se lleva consigo las relaciones que la nombran.
 *
 *  Una relación guarda el NOMBRE de la columna, así que sin esto renombrar
 *  dejaba la clave foránea apuntando a una columna que ya no existe: la marca
 *  (FK) desaparecía de la tarjeta y el SQL salía con un nombre inventado.
 *  No se toca nada si otra columna de la tabla sigue llamándose igual que
 *  antes, porque entonces no se sabría a cuál de las dos se refiere. */
function renameColInRelations(tbl, antes, ahora) {
  if (!antes || antes === ahora) return;
  if (tbl.columns.some((c) => c !== undefined && c.name === antes)) return;
  for (const r of design.relations) {
    for (const p of r.cols) {
      if (r.fromTable === tbl.id && p.from === antes) p.from = ahora;
      if (r.toTable === tbl.id && p.to === antes) p.to = ahora;
    }
  }
}

/** Los nombres de las columnas que forman la clave primaria, EN SU ORDEN, que
 *  es el que sale en el `FOREIGN KEY (a, b)` y no da igual. */
function pkNames(tbl) {
  return tbl.columns.filter((c) => c.pk).map((c) => c.name);
}

/** Quita de las relaciones una columna que se acaba de borrar.
 *
 *  Sin esto la relación seguía nombrando una columna que ya no existe: la marca
 *  (FK) se perdía y el script salía con una clave foránea sobre un nombre
 *  inventado. La relación que se queda sin ningún par se va con ellos, porque
 *  una clave foránea sin columnas no es nada. */
function dropColFromRelations(tbl, nombre) {
  for (const r of design.relations) {
    r.cols = r.cols.filter(
      (p) => !((r.fromTable === tbl.id && p.from === nombre) || (r.toTable === tbl.id && p.to === nombre))
    );
  }
  design.relations = design.relations.filter((r) => r.cols.length);
}

function mismoConjunto(a, b) {
  return a.length === b.length && a.every((x) => b.includes(x));
}

/** Pone al día las relaciones que heredaban la clave primaria de `padre`
 *  después de que esa clave haya cambiado.
 *
 *  En ERwin la clave del padre y la que migró a la hija son la misma clave
 *  vista dos veces, así que meter o sacar una columna de la primaria tiene que
 *  mover la foránea con ella. Si no, el modelo dice dos cosas distintas y el
 *  script sale apuntando a columnas que ya no son clave de nadie, que es
 *  justamente lo que el motor rechaza.
 *
 *  Solo se tocan las relaciones que heredaban ESA clave —las que apuntaban
 *  exactamente a las columnas que eran la primaria—; una que señale a propósito
 *  otra columna del padre la puso el usuario y se queda como está. Las que una
 *  tabla se hace a sí misma tampoco: ahí el nombre de la columna de la hija no
 *  puede ser el mismo que el del padre y no hay respuesta automática que valga.
 *
 *  Lo que sale de la clave no se borra de la hija: la columna sigue ahí con sus
 *  datos, solo deja de ser foránea. Y si el padre se queda sin clave ninguna no
 *  se toca nada, porque eso es casi siempre un paso intermedio mientras se
 *  edita y no la intención. */
function resyncRelations(padre, pkAntes) {
  const pkAhora = pkNames(padre);
  if (!pkAhora.length) return false;
  if (pkAntes.join("\u0000") === pkAhora.join("\u0000")) return false;
  let cambio = false;
  for (const r of design.relations) {
    if (r.toTable !== padre.id || r.fromTable === r.toTable) continue;
    if (!mismoConjunto(r.cols.map((p) => p.to), pkAntes)) continue;
    const hija = dzTableById(r.fromTable);
    if (!hija) continue;
    r.cols = pkAhora.map((nombre) => {
      // La columna que ya estaba conserva el nombre que tenga en la hija: puede
      // no ser el del padre y es decisión del usuario.
      const ya = r.cols.find((p) => p.to === nombre);
      if (ya) return ya;
      migrateKeyColumn(hija, nombre, padre.columns.find((c) => c.name === nombre));
      return { from: nombre, to: nombre };
    });
    cambio = true;
  }
  return cambio;
}

/** Hace un cambio que puede mover la clave primaria de `tbl` y deja detrás las
 *  relaciones al día. Las dos cosas que la mueven —marcar PK y reordenar las
 *  columnas— pasan por aquí para que ninguna se olvide. */
function withPkSync(tbl, hacer) {
  const antes = pkNames(tbl);
  hacer();
  resyncRelations(tbl, antes);
  saveDesign();
  renderDesigner();
}

/** Una fila del EDITOR: aquí sí se escribe. La tarjeta del lienzo no usa esto.
 *
 *  En ERwin la entidad del diagrama es una vista y se edita en su propio
 *  diálogo; meter el formulario dentro de la caja obligaba a estrujar siete
 *  controles en el ancho de una tabla. */
function buildColRow(tbl, col, idx) {
  const li = document.createElement("li");
  li.className = "dz-col";

  const name = document.createElement("input");
  name.type = "text";
  name.className = "dz-c-name";
  name.value = dzLogical() ? col.logical : col.name;
  name.placeholder = dzLogical() ? col.name || t("dz.colName") : t("dz.colName");
  name.addEventListener("input", () => {
    if (dzLogical()) {
      // El nombre lógico no lo nombra nada: no hay relaciones que arrastrar.
      col.logical = name.value;
    } else {
      const antes = col.name;
      col.name = name.value;
      renameColInRelations(tbl, antes, col.name);
      renameColInIndexes(tbl, antes, col.name);
    }
    saveDesign();
    renderCanvasKeepingEditor();
  });

  const mover = (delta) => {
    const destino = idx + delta;
    if (destino < 0 || destino >= tbl.columns.length) return;
    // Por `withPkSync` porque mover una columna de la clave cambia el ORDEN de
    // la primaria, y ese es el orden del `FOREIGN KEY (a, b)`.
    withPkSync(tbl, () => {
      const [c] = tbl.columns.splice(idx, 1);
      tbl.columns.splice(destino, 0, c);
    });
  };
  const subir = document.createElement("button");
  subir.type = "button";
  subir.className = "dz-icon-btn";
  subir.textContent = "↑";
  subir.title = t("dz.up");
  subir.disabled = idx === 0;
  subir.addEventListener("click", () => mover(-1));
  const bajar = document.createElement("button");
  bajar.type = "button";
  bajar.className = "dz-icon-btn";
  bajar.textContent = "↓";
  bajar.title = t("dz.down");
  bajar.disabled = idx === tbl.columns.length - 1;
  bajar.addEventListener("click", () => mover(1));

  const del = document.createElement("button");
  del.type = "button";
  del.className = "dz-icon-btn";
  del.textContent = "✕";
  del.title = t("dz.delCol");
  del.addEventListener("click", () => {
    const [ido] = tbl.columns.splice(idx, 1);
    // Aquí no hace falta resincronizar: quitando una columna de la clave no
    // aparece ninguna nueva que migrar, y los pares que la nombraban se van con
    // ella, que es exactamente la clave que queda.
    dropColFromRelations(tbl, ido.name);
    dropColFromIndexes(tbl, ido.name);
    saveDesign();
    renderDesigner();
  });

  li.append(
    name,
    buildTypeCell(col),
    buildAutoCell(col),
    buildDefaultCell(col),
    buildNoteCell(col),
    flagLabel("PK", col.pk, (v) => withPkSync(tbl, () => { col.pk = v; })),
    flagLabel("NN", col.nn, (v) => { col.nn = v; saveDesign(); renderCanvasKeepingEditor(); }),
    subir,
    bajar,
    del
  );
  return li;
}

/** ¿Esta columna es el lado hijo de alguna relación? Entonces lleva (FK). */
function colIsFk(tbl, col) {
  return design.relations.some(
    (r) => r.fromTable === tbl.id && r.cols.some((p) => p.from === col.name)
  );
}

/** ¿La tabla depende de otra para identificarse?
 *
 *  Lo es cuando alguna columna de su clave primaria es además foránea: la fila
 *  no existe sin su padre. ERwin las dibuja con las esquinas redondeadas. */
function tableIsDependent(tbl) {
  return tbl.columns.some((c) => c.pk && colIsFk(tbl, c));
}

/** La columna escrita como la escribe ERwin: `Nombre: varchar(500) NOT NULL`.
 *
 *  Una sola línea y no el nombre a un lado y el tipo al otro. Con quince
 *  columnas —que es lo que tiene una tabla de verdad— dos columnas de texto se
 *  pelean por el ancho de la caja y acaban las dos recortadas; en una línea, la
 *  caja mide lo que mida la más larga y se lee entera.
 *
 *  El orden es el del DDL (`int IDENTITY(1,1) NOT NULL`) para que lo que se lee
 *  en el diagrama sea lo que va a salir en el script. La nulabilidad se escribe
 *  siempre, también cuando admite nulos: en un diagrama que se mira de lejos,
 *  que falte una palabra no se distingue de que nadie la haya decidido. */
function dzColLine(tbl, col) {
  // En lógico, solo el nombre. Un tipo de motor no existe en un modelo de
  // negocio, y enseñar `varchar(500)` en una vista que se llama lógica sería
  // decir que sí existe.
  if (dzLogical()) {
    // El dominio SÍ sale en lógico: es un concepto del modelo, no del motor
    // —«esto es un Código»—, y es la única forma de tipo que tiene sentido ahí.
    const d = col.domain ? ": " + col.domain : "";
    return colDisplay(col) + d + (colIsFk(tbl, col) ? " (FK)" : "");
  }
  let s = col.name + ": " + fullType(col);
  if (col.auto && dz) s += " " + dzAutoLabel(col.auto);
  s += col.pk || col.nn ? " NOT NULL" : " NULL";
  if (colIsFk(tbl, col)) s += " (FK)";
  return s;
}

/** Una fila de la TARJETA: solo se lee. */
function buildCardRow(tbl, col) {
  const li = document.createElement("li");
  // Clave es la primaria Y la foranea: al mirar de lejos lo que se quiere saber
  // es quien identifica a quien y por donde se unen, y una foranea escondida
  // deja una linea entre dos tablas sin decir por que columna va.
  li.className = "dz-ro" + (col.pk || colIsFk(tbl, col) ? " es-clave" : "");
  li.dataset.col = col.name;

  // La agarradera de la relación: de aquí se tira hasta la otra tabla.
  const grip = document.createElement("span");
  grip.className = "dz-grip";
  grip.title = t("dz.dragHint");
  grip.addEventListener("mousedown", (e) => startLink(e, tbl, col));

  // La llave de la clave primaria, como la de ERwin. Dibujada y no un emoji: a
  // diez píxeles un emoji sale borroso, de un color que no se puede cambiar y
  // distinto en cada sistema. Las filas que no son clave llevan el mismo hueco
  // vacío, para que los nombres de todas empiecen en la misma columna.
  const llave = document.createElementNS(SVGNS, "svg");
  llave.setAttribute("class", "dz-ro-key");
  llave.setAttribute("viewBox", "0 0 14 14");
  if (col.pk) {
    llave.innerHTML =
      '<circle cx="4.4" cy="4.4" r="2.6" fill="none" stroke="currentColor" stroke-width="1.5"/>' +
      '<path d="M6.3 6.3L12 12M9.3 9.3l1.4-1.4M10.8 10.8l1.4-1.4" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>';
  }

  const txt = document.createElement("span");
  txt.className = "dz-ro-txt";
  txt.textContent = dzColLine(tbl, col);
  // El título trae la línea entera por si la caja la recorta: así no hay que
  // abrir el editor para leer un tipo largo.
  txt.title = unaLinea(col.note) ? txt.textContent + "\n\n" + unaLinea(col.note) : txt.textContent;

  li.append(grip, llave, txt);
  return li;
}

/** La tarjeta del lienzo: la entidad, como la dibuja ERwin. La clave primaria
 *  arriba, una línea, y debajo lo demás. No se escribe aquí: doble clic. */
function buildDesignCard(tbl) {
  const card = document.createElement("div");
  card.className = "dz-table" + (tableIsDependent(tbl) ? " dependiente" : "");
  card.dataset.id = tbl.id;
  if (tbl.color) card.dataset.color = tbl.color;
  const pos = tblPos(tbl);
  card.style.left = pos.x + "px";
  card.style.top = pos.y + "px";
  // El tamaño es del usuario: lo ajusta tirando de la esquina y se guarda. Sin
  // alto la tarjeta mide lo que midan sus columnas, que es lo corriente; con él
  // la lista se desplaza dentro y la tarjeta deja de comerse el lienzo.
  if (tbl.w) card.style.width = tbl.w + "px";
  // El alto a mano solo manda si se estan ensenando las columnas: guardado para
  // una tabla de quince, deja la tarjeta igual de alta cuando solo se ve el
  // nombre, que es justo lo contrario de lo que se pide al bajar el detalle.
  if (tbl.h && dzDetalle === "todo") card.style.height = tbl.h + "px";
  // La definicion, en el aviso emergente de la tarjeta: en el lienzo no cabe
  // escrita, y es justo lo que se quiere saber al pasar por encima de una tabla
  // que no se conoce.
  card.title = unaLinea(tbl.note) ? unaLinea(tbl.note) + "\n\n" + t("dz.editHint") : t("dz.editHint");
  if (dzMarcada(tbl.id)) card.classList.add("sel");
  // Pulsar la tarjeta la selecciona en el árbol: el lienzo y el árbol son dos
  // vistas de lo mismo y señalar en una tiene que verse en la otra.
  card.addEventListener("mousedown", (e) => {
    if (e.ctrlKey || e.metaKey) { dzAlternaMarca(tbl.id); return; }
    // Pulsar una que YA está marcada no deshace el grupo: si no, arrastrar
    // cinco tablas sería imposible, porque el propio clic de agarrar dejaría
    // solo esa. Para quedarte con una sola, se pulsa fuera y luego en ella.
    if (dzMarcada(tbl.id) && dzTablasMarcadas().length > 1) {
      dzSel = { kind: "table", id: tbl.id };
      renderTree();
      renderStatus();
      marcarSeleccion();
      return;
    }
    dzSelect("table", tbl.id);
  });
  // Con una herramienta de relación armada, la tarjeta ENTERA es la agarradera:
  // se sale del padre y se suelta en la hija, sin apuntar a una columna. En
  // captura para adelantarse al arrastre de mover y a la selección, que si no
  // se quedarían con el ratón antes de llegar aquí.
  card.addEventListener("mousedown", (e) => {
    if (dzTool === "select" || dzTool === "table") return;
    if (e.target.closest("button, input, select")) return;
    startLink(e, tbl, null);
  }, true);
  card.addEventListener("dblclick", (e) => {
    if (e.target.closest("button, .dz-resize, .dz-grip")) return;
    openTableEditor(tbl);
  });

  const head = document.createElement("div");
  head.className = "dz-head";

  // De aquí se agarra la tabla para moverla.
  const mover = document.createElement("span");
  mover.className = "dz-move";
  mover.title = t("dz.move");
  mover.textContent = "∷";

  const nombre = document.createElement("span");
  nombre.className = "dz-name-ro";
  nombre.textContent = tblName(tbl);

  const esquema = document.createElement("span");
  esquema.className = "dz-schema-ro dz-schema-only";
  esquema.hidden = !dz?.supports_schemas || dzLogical();
  esquema.textContent = tblSchema(tbl);
  esquema.title = t("dz.schemaOf");

  const editar = document.createElement("button");
  editar.type = "button";
  editar.className = "dz-icon-btn";
  editar.textContent = "✎";
  editar.title = t("dz.editCols");
  editar.addEventListener("click", () => openTableEditor(tbl));

  const delBtn = document.createElement("button");
  delBtn.type = "button";
  delBtn.className = "dz-icon-btn";
  delBtn.textContent = "✕";
  // Dentro de un area la X quita del AREA, no del modelo: el recorte es una
  // vista y lo que se quita de una vista no se borra de lo que la vista mira.
  delBtn.title = dzArea() ? t("dz.areaRemove") : t("dz.delTable");
  delBtn.addEventListener("click", () => {
    const ar = dzArea();
    if (ar) {
      ar.tables = ar.tables.filter((x) => x !== tbl.id);
      delete ar.pos[tbl.id];
      saveDesign();
      renderDesigner();
      return;
    }
    dropTableFromAreas(tbl.id);
    design.tables = design.tables.filter((x) => x.id !== tbl.id);
    design.relations = design.relations.filter((r) => r.fromTable !== tbl.id && r.toTable !== tbl.id);
    saveDesign();
    renderDesigner();
  });

  head.append(mover, nombre, esquema, editar, delBtn);
  makeDesignDraggable(card, head, tbl);
  card.appendChild(head);

  // Dos compartimentos, como en ERwin: la clave primaria arriba, separada por
  // una línea de lo demás. Es lo que distingue de un vistazo qué identifica la
  // fila de qué la describe.
  const claves = tbl.columns.filter((c) => c.pk);
  const resto = tbl.columns.filter((c) => !c.pk);

  const ulPk = document.createElement("ul");
  ulPk.className = "dz-cols dz-pk-box";
  for (const c of claves) ulPk.appendChild(buildCardRow(tbl, c));
  if (claves.length) card.appendChild(ulPk);

  const ul = document.createElement("ul");
  ul.className = "dz-cols";
  for (const c of resto) ul.appendChild(buildCardRow(tbl, c));
  card.appendChild(ul);

  if (!tbl.columns.length) {
    const vacio = document.createElement("div");
    vacio.className = "dz-ro-empty";
    vacio.textContent = t("dz.noCols");
    card.appendChild(vacio);
  }

  const tirador = document.createElement("span");
  tirador.className = "dz-resize";
  tirador.title = t("dz.resize");
  tirador.addEventListener("mousedown", (e) => startResize(e, card, tbl));
  // Doble clic en el tirador: la tarjeta vuelve a medir lo que midan sus
  // columnas. Es la salida de un alto que quedó mal y no hay que adivinarla,
  // porque la propia esquina es donde uno la busca.
  tirador.addEventListener("dblclick", (e) => {
    e.preventDefault();
    e.stopPropagation();
    delete tbl.w;
    delete tbl.h;
    saveDesign();
    renderDesigner();
  });
  card.appendChild(tirador);
  return card;
}

// ── El editor de la tabla ────────────────────────────────────────────────────

/** Lo que vuelve a pintar la lista de columnas del editor cuando está abierto.
 *  `renderDesigner` lo llama para que el diálogo y el lienzo no se separen:
 *  cambiar un tipo en el diálogo rehace sus controles y además la tarjeta. */
let dzEditorRefresh = null;

/** El editor de la tabla, que en ERwin sale al hacer doble clic en la entidad.
 *
 *  Los cambios entran en el modelo según se hacen, sin Aceptar ni Cancelar: así
 *  la tarjeta de detrás va enseñando el resultado, que es media gracia de tener
 *  el lienzo. Para deshacer está quitar lo puesto. */
function openTableEditor(tbl) {
  const back = document.createElement("div");
  back.className = "dz-modal-back";
  const caja = document.createElement("div");
  caja.className = "dz-modal dz-editor";

  const head = document.createElement("div");
  head.className = "dz-modal-head";
  head.textContent = t("dz.tableTitle");
  caja.appendChild(head);

  const body = document.createElement("div");
  body.className = "dz-modal-body";

  // Nombre y esquema de la tabla
  const arriba = document.createElement("div");
  arriba.className = "dz-ed-head";

  // En lógico se escribe el nombre lógico, en físico el físico. La vista manda
  // qué nombre se ve Y cuál se escribe: si se vieran los dos a la vez habría que
  // explicar cuál es cuál en cada caja.
  const lblNombre = document.createElement("label");
  const spNombre = document.createElement("span");
  spNombre.textContent = dzLogical() ? t("dz.logicalName") : t("dz.tableName");
  const inNombre = document.createElement("input");
  inNombre.type = "text";
  inNombre.value = dzLogical() ? tbl.logical : tbl.name;
  // Vacío quiere decir «el mismo que el físico», y el marcador de posición lo
  // enseña para que no parezca que falta algo.
  if (dzLogical()) inNombre.placeholder = tbl.name;
  inNombre.addEventListener("input", () => {
    if (dzLogical()) tbl.logical = inNombre.value;
    else tbl.name = inNombre.value;
    saveDesign();
    renderCanvasKeepingEditor();
  });
  lblNombre.append(spNombre, inNombre);
  arriba.appendChild(lblNombre);

  let lblEsquema = null;
  if (dz?.supports_schemas) {
    const lblEsq = document.createElement("label");
    lblEsquema = lblEsq;
    const spEsq = document.createElement("span");
    spEsq.textContent = t("dz.schema");
    const selEsq = document.createElement("select");
    const rellenar = () => {
      selEsq.replaceChildren(...dzSchemas().map((s) => new Option(s, s)), new Option(t("dz.newSchema"), "__new__"));
      selEsq.value = tblSchema(tbl);
    };
    rellenar();
    selEsq.addEventListener("change", async () => {
      if (selEsq.value === "__new__") {
        const nuevo = await askNewSchema();
        tbl.schema = nuevo || tblSchema(tbl);
        rellenar();
      } else {
        tbl.schema = selEsq.value;
      }
      saveDesign();
      renderDesigner();
      rellenar();
    });
    lblEsq.append(spEsq, selEsq);
    arriba.appendChild(lblEsq);
  }
  // El color de la tabla, junto al nombre y al esquema: es una propiedad de la
  // tabla como las otras dos y aquí es donde se buscan.
  const lblColor = document.createElement("label");
  lblColor.className = "dz-color-pick";
  const spColor = document.createElement("span");
  spColor.textContent = t("dz.color");
  const muestras = document.createElement("div");
  muestras.className = "dz-colors";
  const marcar = () => {
    muestras.querySelectorAll(".dz-swatch").forEach((b) => {
      b.classList.toggle("active", (tbl.color || "") === b.dataset.color);
    });
  };
  for (const c of DZ_COLORS) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "dz-swatch";
    b.dataset.color = c.id;
    b.title = t(c.key);
    b.addEventListener("click", () => {
      tbl.color = c.id;
      saveDesign();
      marcar();
      // Sin rehacer las filas del editor: solo cambió el color de la caja.
      renderCanvasKeepingEditor();
    });
    muestras.appendChild(b);
  }
  marcar();
  lblColor.append(spColor, muestras);
  arriba.appendChild(lblColor);

  body.appendChild(arriba);

  // La definicion de la TABLA, en un recuadro de varias lineas y debajo del
  // nombre: es lo primero que alguien quiere leer de una tabla que no conoce, y
  // es un parrafo, no una pista de rejilla. Se ve en las dos vistas, porque
  // explicar que es una tabla no es ni cosa del negocio ni cosa del motor.
  const lblNota = document.createElement("label");
  lblNota.className = "dz-note-box";
  const spNota = document.createElement("span");
  spNota.textContent = t("dz.tableNote");
  const taNota = document.createElement("textarea");
  taNota.rows = 2;
  taNota.value = tbl.note || "";
  taNota.placeholder = t("dz.noteHint");
  taNota.addEventListener("input", () => { tbl.note = taNota.value; saveDesign(); renderCanvasKeepingEditor(); });
  lblNota.append(spNota, taNota);
  body.appendChild(lblNota);

  // La cabecera de la rejilla. Va fuera de la lista para que no se desplace con
  // ella, y usa la misma plantilla de columnas, que es lo que hace que una fila
  // de `uniqueidentifier` (sin longitud) y una de `varchar(500)` se lean como
  // una tabla y no como dos filas de anchos distintos.
  const th = document.createElement("div");
  // Columnas, indices y comprobaciones son PESTANAS, no tres bloques uno
  // debajo de otro.
  //
  // Apiladas se repartian el alto del dialogo, y el reparto salia al reves de
  // lo que uno quiere: una tabla de quince columnas ensenaba cinco —el resto
  // habia que buscarlo desplazando una lista dentro de un dialogo que ya se
  // desplaza— mientras «Sin indices» y «Sin comprobaciones» se llevaban
  // doscientos cincuenta pixeles para no decir nada. Con pestanas, la que
  // miras se queda con TODO el alto.
  //
  // Lo que se pierde con pestanas es ver de un vistazo si la tabla tiene
  // indices sin ir a mirar, y por eso cada pestana lleva su numero.
  const panelCols = document.createElement("div");
  panelCols.className = "dz-ed-panel";

  const tiras = document.createElement("div");
  tiras.className = "dz-ed-tabs";
  tiras.setAttribute("role", "tablist");
  const botones = {};
  for (const [clave, texto] of [["cols", t("dz.tabCols")], ["ix", t("dz.indexes")], ["chk", t("dz.checks")]]) {
    const b = document.createElement("button");
    b.type = "button";
    b.setAttribute("role", "tab");
    b.dataset.pest = clave;
    const sp = document.createElement("span");
    sp.textContent = texto;
    const n = document.createElement("i");
    n.className = "dz-ed-tabn";
    b.append(sp, n);
    b.addEventListener("click", () => verPestana(clave));
    tiras.appendChild(b);
    botones[clave] = { b, n };
  }

  let pestana = "cols";
  const verPestana = (cual) => {
    // En logico solo hay columnas: un indice no existe en un modelo de negocio,
    // igual que el esquema y el tipo del motor. Sin nada que elegir, la tira de
    // pestanas sobra.
    const soloCols = dzLogical();
    tiras.hidden = soloCols;
    if (soloCols) cual = "cols";
    pestana = cual;
    panelCols.hidden = cual !== "cols";
    ixCaja.hidden = cual !== "ix";
    chkCaja.hidden = cual !== "chk";
    for (const [clave, o] of Object.entries(botones)) {
      o.b.classList.toggle("sel", clave === cual);
      o.b.setAttribute("aria-selected", String(clave === cual));
    }
  };

  panelCols.appendChild(th);

  const ul = document.createElement("ul");
  panelCols.appendChild(ul);

  // La cabecera y la rejilla se rehacen en cada pasada, no una sola vez: con el
  // dialogo abierto se puede cambiar de vista, y la plantilla de columnas de
  // logico tiene tres huecos y la de fisico cinco. Montandola una vez, cambiar
  // de vista dejaba las filas en logico bajo una cabecera de fisico.
  const pintarCabecera = () => {
    th.className = "dz-col dz-ed-th" + (dzLogical() ? " logica" : "");
    ul.className = "dz-cols dz-ed-cols" + (dzLogical() ? " logica" : "");
    th.replaceChildren();
    const cabeceras = dzLogical()
      ? [t("dz.logicalCol"), t("dz.thNote"), "PK", "NN"]
      : [t("dz.colName"), t("dz.colType"), t("dz.thAuto"), t("dz.thDefault"), t("dz.thNote"), "PK", "NN"];
    for (const txt of cabeceras) {
      const sp = document.createElement("span");
      sp.textContent = txt;
      th.appendChild(sp);
    }
  };

  // Los indices y las comprobaciones viven en el mismo dialogo que las
  // columnas, no en otra ventana: son propiedades fisicas de la tabla y se
  // deciden mirando sus columnas, que estan a una pestana.
  const ixCaja = document.createElement("div");
  ixCaja.className = "dz-ix-box";

  // Las comprobaciones, debajo de los indices y en el mismo dialogo, por lo
  // mismo: son fisicas y se escriben mirando las columnas que tienen al lado.
  const chkCaja = document.createElement("div");
  chkCaja.className = "dz-ix-box";

  const pintar = () => {
    pintarCabecera();
    ul.replaceChildren();
    tbl.columns.forEach((c, i) => ul.appendChild(buildColRow(tbl, c, i)));
    if (!tbl.columns.length) {
      const p = document.createElement("p");
      p.className = "empty";
      p.textContent = t("dz.noCols");
      ul.appendChild(p);
    }
    spNombre.textContent = dzLogical() ? t("dz.logicalName") : t("dz.tableName");
    inNombre.value = dzLogical() ? tbl.logical : tbl.name;
    inNombre.placeholder = dzLogical() ? tbl.name : "";
    if (lblEsquema) lblEsquema.hidden = dzLogical();
    for (const [clave, cuantos] of [["cols", tbl.columns.length], ["ix", tblIndexes(tbl).length], ["chk", tblChecks(tbl).length]]) {
      botones[clave].n.textContent = String(cuantos);
      // Un cero no pesa lo mismo que un tres: se dice, pero apagado.
      botones[clave].n.classList.toggle("cero", cuantos === 0);
    }
    verPestana(pestana);
    ixCaja.replaceChildren();
    const tt = document.createElement("div");
    tt.className = "dz-ix-tt";
    const sp = document.createElement("span");
    sp.textContent = t("dz.indexes");
    const mas = document.createElement("button");
    mas.type = "button";
    mas.className = "btn ghost";
    mas.textContent = t("dz.ixAdd");
    // Un indice nuevo nace sobre la primera columna que no sea la primaria
    // entera: casi siempre es esa, y si no, se cambia en el desplegable.
    mas.addEventListener("click", () => {
      const col = tbl.columns.find((c) => !c.pk) || tbl.columns[0];
      if (!col) return;
      tblIndexes(tbl).push({ name: "", unique: false, cols: [col.name] });
      saveDesign();
      pintar();
    });
    tt.append(sp, mas);
    ixCaja.append(tt, buildIndexRows(tbl, pintar));

    chkCaja.replaceChildren();
    const ct = document.createElement("div");
    ct.className = "dz-ix-tt";
    const csp = document.createElement("span");
    csp.textContent = t("dz.checks");
    const cmas = document.createElement("button");
    cmas.type = "button";
    cmas.className = "btn ghost";
    cmas.textContent = t("dz.chkAdd");
    // Nace vacia: la condicion no se puede adivinar, y una inventada habria que
    // borrarla antes de escribir la de verdad.
    cmas.addEventListener("click", () => {
      tblChecks(tbl).push({ name: "", expr: "" });
      saveDesign();
      pintar();
    });
    ct.append(csp, cmas);
    chkCaja.append(ct, buildCheckRows(tbl, pintar));
  };
  pintar();

  const addCol = document.createElement("button");
  addCol.type = "button";
  addCol.className = "dz-add-col";
  addCol.textContent = "+ " + t("dz.addCol");
  addCol.addEventListener("click", () => {
    tbl.columns.push(newColumn());
    saveDesign();
    renderDesigner();
  });
  panelCols.appendChild(addCol);
  body.append(tiras, panelCols, ixCaja, chkCaja);
  verPestana("cols");
  caja.appendChild(body);

  const foot = document.createElement("div");
  foot.className = "dz-modal-foot";
  const cerrar = document.createElement("button");
  cerrar.type = "button";
  cerrar.className = "btn primary";
  cerrar.textContent = t("dz.close");
  foot.appendChild(cerrar);
  caja.appendChild(foot);

  back.appendChild(caja);
  document.body.appendChild(back);

  // Mientras el diálogo esté abierto, cada repintado del lienzo repinta también
  // sus filas: si no, cambiar un tipo dejaría aquí los controles del anterior.
  dzEditorRefresh = pintar;
  const cerrarlo = () => {
    dzEditorRefresh = null;
    document.removeEventListener("keydown", onKey);
    back.remove();
  };
  const onKey = (e) => { if (e.key === "Escape") { e.preventDefault(); cerrarlo(); } };
  cerrar.addEventListener("click", cerrarlo);
  back.addEventListener("mousedown", (e) => { if (e.target === back) cerrarlo(); });
  document.addEventListener("keydown", onKey);
  inNombre.focus();
  inNombre.select();
}

/** Ajusta el ancho de la tabla tirando de su esquina.
 *
 *  Las dos medidas. El alto no deja un hueco debajo: la lista de columnas se
 *  queda dentro y se desplaza, así que una tabla de treinta columnas cabe en la
 *  tarjeta que uno le dé en vez de estirarse y tapar el resto del diagrama. */
function startResize(e, card, tbl) {
  e.preventDefault();
  e.stopPropagation();
  const x0 = e.clientX;
  const y0 = e.clientY;
  const w0 = card.offsetWidth;
  const h0 = card.offsetHeight;
  const move = (ev) => {
    // Entre la escala: al 50 % el raton anda el doble de lo que crece la caja.
    tbl.w = Math.max(240, Math.round(w0 + (ev.clientX - x0) / dzZoom));
    card.style.width = tbl.w + "px";
    // El suelo deja ver la cabecera y un par de filas: por debajo de eso la
    // tarjeta no dice ni de qué tabla es.
    tbl.h = Math.max(DZ_MIN_H, Math.round(h0 + (ev.clientY - y0) / dzZoom));
    card.style.height = tbl.h + "px";
    drawDesignEdges();
  };
  const up = () => {
    document.removeEventListener("mousemove", move);
    document.removeEventListener("mouseup", up);
    card.classList.remove("resizing");
    saveDesign();
  };
  document.addEventListener("mousemove", move);
  document.addEventListener("mouseup", up);
  card.classList.add("resizing");
}

/** Una columna nueva, con el tipo de texto más corriente del motor. */
function newColumn(name) {
  const texto = dz ? dzFind("varchar") || dzFind("TEXT") || dz.types[0] : null;
  const col = { name: name || "columna", type: texto ? texto.name : "TEXT", a: "", b: "", pk: false, nn: false, auto: "", def: "", note: "" };
  if (texto && texto.args.kind === "length") col.a = String(texto.args.default || "");
  return col;
}

/** La columna clave de una tabla nueva.
 *
 *  Donde el motor tiene un tipo uuid PROPIO se usa ese, con su generador por
 *  defecto: `uniqueidentifier` en SQL Server y `uuid` en PostgreSQL. Donde no
 *  lo tiene se queda el contador, porque el uuid ahí sale prestado —MySQL lo
 *  guardaría en un `char(36)` y SQLite no trae con qué generarlo— y un contador
 *  de verdad es mejor que un uuid de mentira. */
function newPkColumn() {
  if (dz && dz.uuid_default) {
    const ty = (dz.uuid_types || []).map((n) => dzFind(n)).find(Boolean);
    if (ty && /^(uuid|uniqueidentifier)$/i.test(ty.name)) {
      return { name: "id", type: ty.name, a: "", b: "", pk: true, nn: true, auto: "uuid", def: "" };
    }
  }
  return { name: "id", type: dzIntType(), a: "", b: "", pk: true, nn: true, auto: dz ? "identity" : "", def: "" };
}

/** El entero del motor: `int` en SQL Server y MySQL, `integer` en PostgreSQL,
 *  `INTEGER` en SQLite. Sin catálogo, el nombre que los cuatro entienden. */
function dzIntType() {
  const ty = dz ? dzFind("int") || dzFind("integer") || dzFind("INTEGER") : null;
  return ty ? ty.name : "INTEGER";
}

function makeDesignDraggable(card, handle, tbl) {
  handle.addEventListener("mousedown", (e) => {
    if (e.target.closest("input, button, select")) return; // no arrastres al editar
    e.preventDefault();
    // Si la agarrada está marcada con otras, se mueven TODAS. Cada una guarda
    // de dónde salió, porque el desplazamiento se aplica a su propio sitio y
    // no al de la agarrada: así el grupo conserva su forma.
    const enBloque = dzMarcada(tbl.id) ? dzTablasMarcadas() : [tbl];
    const quienes = (enBloque.length > 1 ? enBloque : [tbl]).map((x) => {
      const p = tblPos(x);
      return { tbl: x, x0: p.x, y0: p.y, card: document.querySelector(`.dz-table[data-id="${x.id}"]`) };
    });
    const start = { x: e.clientX, y: e.clientY };
    const move = (ev) => {
      const dx = (ev.clientX - start.x) / dzZoom;
      const dy = (ev.clientY - start.y) / dzZoom;
      for (const q of quienes) {
        const nx = Math.max(0, Math.round(q.x0 + dx));
        const ny = Math.max(0, Math.round(q.y0 + dy));
        setTblPos(q.tbl, nx, ny);
        if (q.card) {
          q.card.style.left = nx + "px";
          q.card.style.top = ny + "px";
        }
      }
      drawDesignEdges();
    };
    const up = () => {
      document.removeEventListener("mousemove", move);
      document.removeEventListener("mouseup", up);
      handle.classList.remove("dragging");
      saveDesign();
    };
    document.addEventListener("mousemove", move);
    document.addEventListener("mouseup", up);
    handle.classList.add("dragging");
  });
}

// ── Relacionar arrastrando ───────────────────────────────────────────────────

/** Empieza a tirar una relación desde una columna. Mientras se arrastra se
 *  dibuja una línea de goma; al soltar sobre otra tabla sale el diálogo. */
function startLink(e, tbl, col) {
  e.preventDefault();
  e.stopPropagation();
  const canvas = document.getElementById("design-canvas");
  const inicio = dzPunto(e);
  // La herramienta se guarda al empezar: si cambia a mitad del arrastre, manda
  // la que estaba cuando se pulsó. Con la flecha, lo de siempre.
  const tipo = dzTool === "select" || dzTool === "table" ? "noident" : dzTool;
  dzLink = { tbl, col, tipo, from: inicio, to: inicio, movido: false };
  canvas.classList.add("dz-linking");

  const move = (ev) => {
    dzLink.to = dzPunto(ev);
    if (Math.abs(dzLink.to.x - inicio.x) + Math.abs(dzLink.to.y - inicio.y) > 6) dzLink.movido = true;
    drawDesignEdges();
  };
  const up = async (ev) => {
    document.removeEventListener("mousemove", move);
    document.removeEventListener("mouseup", up);
    canvas.classList.remove("dz-linking");
    const tirada = dzLink;
    dzLink = null;
    drawDesignEdges();
    if (!tirada.movido) return; // un clic suelto no es una relación

    const el = document.elementFromPoint(ev.clientX, ev.clientY);
    const card = el && el.closest ? el.closest(".dz-table") : null;
    if (!card) return;
    const destino = dzTableById(card.dataset.id);
    if (!destino) return;
    // Soltar en la misma columna de la que se salió no es nada; en otra columna
    // de la misma tabla sí (una jerarquía que se referencia a sí misma).
    // La fila se busca por su NOMBRE y no por su posición: la tarjeta tiene dos
    // compartimentos (la clave y lo demás), así que el índice no dice cuál es.
    const fila = el.closest(".dz-ro");
    const colDestino = fila ? destino.columns.find((c) => c.name === fila.dataset.col) : null;
    if (destino.id === tirada.tbl.id && colDestino === tirada.col) return;
    // Se arrastra del PADRE a la HIJA, como en ERwin: se sale de la clave que se
    // va a heredar y se suelta sobre la tabla que la recibe.
    if (tirada.tipo === "m2m") makeBridge(tirada.tbl, destino);
    else await askRelation(destino, colDestino, tirada.tbl, tirada.col, tirada.tipo);
    // La herramienta se usa una vez y vuelve la flecha: si se quedara armada no
    // se podría mover una tabla sin acordarse de desarmarla.
    dzSetTool("select");
  };
  document.addEventListener("mousemove", move);
  document.addEventListener("mouseup", up);
}

/** Las acciones que el motor admite al borrar o actualizar el padre. */
function dzActions() {
  const base = [
    { value: "", label: "NO ACTION" },
    { value: "CASCADE", label: "CASCADE" },
    { value: "SET NULL", label: "SET NULL" },
    { value: "SET DEFAULT", label: "SET DEFAULT" },
  ];
  // RESTRICT no existe en SQL Server; en los otros tres sí.
  if (design.dialect !== "sqlserver") base.push({ value: "RESTRICT", label: "RESTRICT" });
  return base;
}

/** El nombre que se propone para una relación nueva: la costumbre
 *  `FK_hija_padre`, con un número detrás si ya está usado. */
/** El nombre por defecto de la relación: fk + Hija + Has + Padre.
 *
 *  `fkUserroleHasUser` se lee como una frase y dice de un vistazo quién depende
 *  de quién, que es lo que uno busca al mirar una lista de claves foráneas. Si
 *  ya existe se le pone un número detrás. */
function dzRelName(hija, padre) {
  const base = "fk" + pascal(hija.name) + "Has" + pascal(padre.name);
  const usados = new Set(design.relations.map((r) => (r.name || "").toLowerCase()));
  if (!usados.has(base.toLowerCase())) return base;
  for (let i = 2; i < 100; i++) {
    const n = base + i;
    if (!usados.has(n.toLowerCase())) return n;
  }
  return base;
}

/** La columna de la hija que recibe la clave foránea, creándola si no está.
 *
 *  Es la «migración de atributos» de ERwin: la clave del padre baja a la hija
 *  con su mismo nombre y su mismo tipo —si no coincidieran, el motor no dejaría
 *  crear la clave foránea— y nace NOT NULL y fuera de la clave primaria, que es
 *  una relación NO identificadora: la fila de la hija existe por sí misma.
 *  Si la hija ya tiene esa columna se usa la suya y no se le toca el tipo.
 *
 *  `identificadora` dice si nace DENTRO de la clave primaria de la hija, que es
 *  toda la diferencia entre los dos tipos de relación. */
function migrateKeyColumn(hija, nombre, colPadre, identificadora) {
  const ya = hija.columns.find((c) => c.name === nombre);
  if (ya) return ya;
  const col = {
    name: nombre,
    type: colPadre ? colPadre.type : "",
    a: colPadre ? colPadre.a : "",
    b: colPadre ? colPadre.b : "",
    pk: !!identificadora,
    nn: true,
    // Nunca un generador: ese valor lo pone el padre, no el motor.
    auto: "",
  };
  hija.columns.push(col);
  return col;
}


/** Las columnas del padre que migran a la hija.
 *
 *  En ERwin la relación hereda la clave primaria ENTERA del padre, así que una
 *  primaria compuesta da una foránea compuesta sin que haya que pedir nada: son
 *  la misma clave vista desde la hija, y partirla la dejaría sin sentido. Solo
 *  cuando se arrastra de una columna que NO es parte de la primaria se hereda
 *  esa sola, porque ahí la intención es señalar esa columna y no la clave. */
function parentKeyCols(padre, colPadre) {
  if (colPadre && !colPadre.pk) return [colPadre];
  const pk = padre.columns.filter((c) => c.pk);
  if (pk.length) return pk;
  return colPadre ? [colPadre] : padre.columns.slice(0, 1);
}

/** Los campos del diálogo que eligen en qué columna de la hija cae cada parte
 *  de la clave del padre: una fila por columna, que es lo que vuelve compuesta
 *  a una clave foránea. `proponer(col, i)` da el nombre preseleccionado. */
function relColFields(hija, padre, clave, proponer) {
  return clave.map((c, i) => {
    const propuesto = proponer(c, i);
    const opciones = hija.columns.map((x) => x.name);
    // La columna propuesta puede no existir todavía en la hija: se ofrece igual
    // y se crea al aceptar.
    if (propuesto && !opciones.includes(propuesto)) opciones.unshift(propuesto);
    return {
      key: "c" + i,
      label: t("dz.relMigrate")
        .replace("{p}", tblPhys(padre) + "." + c.name)
        .replace("{t}", tblPhys(hija)),
      type: "select",
      options: opciones,
      value: propuesto,
    };
  });
}

/** Lee del diálogo los pares columna-de-la-hija → columna-del-padre.
 *
 *  Dos partes de la clave no pueden caer en la misma columna de la hija —el
 *  motor no admite una foránea con la columna repetida—, así que la segunda se
 *  descarta. Con los nombres que se proponen eso no pasa nunca; solo si se
 *  elige la misma a mano. */
function relColsFromVals(vals, clave) {
  const cols = [];
  clave.forEach((c, i) => {
    const nombre = vals["c" + i];
    if (nombre && !cols.some((p) => p.from === nombre)) cols.push({ from: nombre, to: c.name });
  });
  return cols;
}

/** Mete (o saca) de la clave primaria de la hija las columnas de la relación.
 *
 *  Eso ES el tipo de relación, no una etiqueta que lo acompañe: identificadora
 *  quiere decir que la clave del padre forma parte de la clave de la hija, y por
 *  eso su fila no existe sin él. No se guarda en ninguna parte —`relIsIdentifying`
 *  lo lee de las columnas— así que el rótulo no puede decir una cosa mientras el
 *  modelo dice otra, ni el script salir de una tercera. */
function applyRelKind(hija, cols, identificadora) {
  for (const p of cols) {
    const c = hija.columns.find((x) => x.name === p.from);
    if (c) c.pk = !!identificadora;
  }
}

/** Los dos campos del diálogo que eligen el tipo. */
function relKindField(identificadora) {
  return {
    key: "kind",
    label: t("dz.relType"),
    type: "select",
    options: [
      { value: "noident", label: t("dz.typeNoIdent") },
      { value: "ident", label: t("dz.typeIdent") },
    ],
    value: identificadora ? "ident" : "noident",
  };
}

/** Los dos campos de las frases. Solo en lógico: una frase verbal es del
 *  modelo de negocio, y en físico el diálogo ya está bastante lleno. */
function relVerbFields(r) {
  if (!dzLogical()) return [];
  return [
    { key: "verb", label: t("dz.verb"), value: (r && r.verb) || "", placeholder: t("dz.verbPh") },
    { key: "verbInv", label: t("dz.verbInv"), value: (r && r.verbInv) || "", placeholder: t("dz.verbInvPh") },
  ];
}

/** Resuelve un muchos a muchos: crea la tabla puente con las dos claves.
 *
 *  Un muchos a muchos no existe en una base de datos; se escribe con una tabla
 *  en medio. ERwin lo dibuja como una línea en el modelo lógico y lo resuelve al
 *  pasar a físico; aquí, que es físico desde el principio, se crea ya.
 *
 *  La puente lleva su propia clave sustituta y las dos foráneas FUERA de la
 *  primaria. Hacerla con una primaria compuesta de las dos claves también sería
 *  correcto, pero esta es la forma que tienen las demás tablas que crea el
 *  diseñador, y marcar PK en las dos columnas la convierte en la otra. */
function makeBridge(a, b) {
  // Una tabla consigo misma sí admite puente (una jerarquía de muchos a muchos),
  // pero entonces las dos claves se llaman igual y hay que distinguirlas: eso lo
  // resuelve `nombreLibre` poniendo el nombre de la tabla detrás.
  const base = pascal(a.name) + pascal(b.name);
  const usados = new Set(design.tables.map((x) => String(x.name || "").toLowerCase()));
  let nombre = base;
  for (let i = 2; usados.has(nombre.toLowerCase()); i++) nombre = base + i;

  const puente = {
    id: "t" + design.seq++,
    name: nombre,
    schema: a.schema || dz?.default_schema || "",
    x: Math.round((tblPos(a).x + tblPos(b).x) / 2),
    y: Math.round(Math.max(tblPos(a).y, tblPos(b).y)) + 220,
    columns: [newPkColumn()],
  };
  design.tables.push(puente);
  dzJoinArea(puente);

  const nombreLibre = (padre, col) =>
    puente.columns.some((x) => x.name === col.name) ? col.name + pascal(padre.name) : col.name;

  for (const padre of [a, b]) {
    const clave = parentKeyCols(padre, null);
    const cols = [];
    for (const c of clave) {
      const nom = nombreLibre(padre, c);
      migrateKeyColumn(puente, nom, c, false);
      cols.push({ from: nom, to: c.name });
    }
    if (!cols.length) continue;
    design.relations.push({
      id: "r" + design.seq++,
      name: dzRelName(puente, padre),
      fromTable: puente.id,
      toTable: padre.id,
      cols,
      onDelete: "",
      onUpdate: "",
    });
  }
  saveDesign();
  renderDesigner();
  dzSelect("table", puente.id);
  const el = document.getElementById("dz-status");
  if (el) el.textContent = t("dz.bridgeMade").replace("{t}", tblPhys(puente));
}

/** El diálogo de un dominio: nombre y tipo. `dom` nulo crea uno nuevo.
 *
 *  Reutiliza los mismos controles del tipo que una columna, porque un dominio
 *  es exactamente eso: un tipo con nombre. Mientras está abierto se engancha a
 *  `dzEditorRefresh` para que cambiar el tipo rehaga sus controles, igual que
 *  hace el editor de la tabla. */
function openDomainEditor(dom) {
  const nuevo = !dom;
  // Se trabaja sobre una copia: si se cancela, el modelo no se ha enterado.
  const d = nuevo
    ? { name: "", type: dz ? (dzFind("varchar") || dz.types[0] || {}).name || "" : "", a: "", b: "", auto: "", def: "", note: "", check: "" }
    : { ...dom };

  const back = document.createElement("div");
  back.className = "dz-modal-back";
  const caja = document.createElement("div");
  caja.className = "dz-modal dz-domain";

  const head = document.createElement("div");
  head.className = "dz-modal-head";
  head.textContent = nuevo ? t("dz.domainNew") : t("dz.domainTitle");
  caja.appendChild(head);

  const body = document.createElement("div");
  body.className = "dz-modal-body";
  caja.appendChild(body);

  const aviso = document.createElement("p");
  aviso.className = "dz-dom-warn";
  aviso.hidden = true;

  let inNombre = null;
  const pintar = () => {
    const foco = document.activeElement === inNombre;
    const pos = inNombre ? inNombre.selectionStart : 0;
    body.replaceChildren();

    const lbl = document.createElement("label");
    const sp = document.createElement("span");
    sp.textContent = t("dz.domainName");
    inNombre = document.createElement("input");
    inNombre.type = "text";
    inNombre.value = d.name;
    inNombre.placeholder = "Codigo";
    inNombre.addEventListener("input", () => { d.name = inNombre.value; aviso.hidden = true; });
    lbl.append(sp, inNombre);

    const lblTipo = document.createElement("label");
    const spTipo = document.createElement("span");
    spTipo.textContent = t("dz.colType");
    const fila = document.createElement("div");
    fila.className = "dz-dom-type";
    fila.append(buildTypeCell(d), buildAutoCell(d));
    lblTipo.append(spTipo, fila);

    // El valor por defecto en su propia linea y no al lado del tipo: la caja del
    // dominio es estrecha y ahi dentro ya van el desplegable y la longitud.
    const lblDef = document.createElement("label");
    const spDef = document.createElement("span");
    spDef.textContent = t("dz.thDefault");
    lblDef.append(spDef, buildDefaultCell(d));

    // La regla del dominio. Dentro se llama `VALUE`, igual que en el
    // `CREATE DOMAIN` de PostgreSQL, y al generar se cambia por el nombre de
    // cada columna que use el dominio.
    const lblCk = document.createElement("label");
    const spCk = document.createElement("span");
    spCk.textContent = t("dz.domainCheck");
    const inCk = document.createElement("input");
    inCk.type = "text";
    inCk.value = d.check || "";
    inCk.placeholder = "VALUE >= 0";
    inCk.addEventListener("input", () => { d.check = inCk.value; });
    const pistaCk = document.createElement("small");
    pistaCk.className = "dz-dom-hint";
    pistaCk.textContent = t("dz.domainCheckHint");
    lblCk.append(spCk, inCk, pistaCk);

    // Para que sirve el dominio, en palabras. Viaja al comentario de la base
    // igual que la de una columna.
    const lblNota = document.createElement("label");
    const spNota = document.createElement("span");
    spNota.textContent = t("dz.domainNote");
    const inNota = document.createElement("input");
    inNota.type = "text";
    inNota.value = d.note || "";
    inNota.placeholder = t("dz.domainNotePh");
    inNota.addEventListener("input", () => { d.note = inNota.value; });
    lblNota.append(spNota, inNota);

    body.append(lbl, lblTipo, lblDef, lblCk, lblNota, aviso);
    if (foco && inNombre) { inNombre.focus(); inNombre.setSelectionRange(pos, pos); }
  };
  pintar();

  const foot = document.createElement("div");
  foot.className = "dz-modal-foot";
  const cancelar = document.createElement("button");
  cancelar.type = "button";
  cancelar.className = "btn ghost";
  cancelar.textContent = t("btn.cancel");
  const ok = document.createElement("button");
  ok.type = "button";
  ok.className = "btn primary";
  ok.textContent = t("btn.ok");
  foot.append(cancelar, ok);
  caja.appendChild(foot);

  back.appendChild(caja);
  document.body.appendChild(back);

  const antes = dzEditorRefresh;
  dzEditorRefresh = pintar;
  const cerrar = () => {
    dzEditorRefresh = antes;
    document.removeEventListener("keydown", onKey);
    back.remove();
  };
  const onKey = (e) => { if (e.key === "Escape") { e.preventDefault(); cerrar(); } };
  document.addEventListener("keydown", onKey);
  cancelar.addEventListener("click", cerrar);
  back.addEventListener("mousedown", (e) => { if (e.target === back) cerrar(); });

  ok.addEventListener("click", () => {
    const nombre = d.name.trim();
    if (!nombre) return;
    // Dos dominios con el mismo nombre no se podrían distinguir: las columnas
    // los referencian por nombre.
    const choca = (design.domains || []).some((x) => x !== dom && x.name === nombre);
    if (choca) { aviso.textContent = t("dz.domainDup"); aviso.hidden = false; return; }
    const viejo = dom ? dom.name : "";
    // `def` entra aqui, que antes NO entraba: el editor lo mostraba, dejaba
    // escribirlo y al aceptar lo tiraba, asi que un dominio con valor por
    // defecto lo perdia en cuanto alguien lo abria.
    const guardado = {
      name: nombre, type: d.type, a: d.a, b: d.b, auto: d.auto,
      def: d.def || "", note: d.note || "", check: (d.check || "").trim(),
    };
    if (nuevo) design.domains.push(guardado);
    else Object.assign(dom, guardado);
    // Renombrarlo arrastra a sus columnas: si no, se quedarían apuntando a un
    // dominio que ya no existe y perderían el vínculo sin que nadie lo pidiera.
    if (viejo && viejo !== nombre) {
      for (const tbl of design.tables) {
        for (const c of tbl.columns) if (c.domain === viejo) c.domain = nombre;
      }
    }
    saveDesign();
    cerrar();
    renderDesigner();
  });

  if (inNombre) inNombre.focus();
}

/** El diálogo de la relación, como el de ERwin: el nombre, las columnas que la
 *  hija hereda y qué hacer cuando el padre cambia o desaparece. */
async function askRelation(hija, colHija, padre, colPadre, tipo) {
  const acciones = dzActions();
  const clave = parentKeyCols(padre, colPadre);
  if (!clave.length) return;
  // El nombre que se propone en la hija es el mismo de la columna del padre,
  // que es como se lee un modelo de ERwin. Solo si se soltó justo encima de una
  // columna de la hija, y la clave es de una sola, manda esa.
  //
  // Si la hija YA tiene una columna con ese nombre, se propone con el nombre de
  // la tabla padre detrás: con la clave sustituta que pone el diseñador, todas
  // las tablas tienen una columna `id`, y heredar `id` sobre `id` convertiría la
  // propia clave de la hija en foránea sin que nadie lo haya pedido. Es el
  // «rolename» de ERwin.
  const proponer = (c) => {
    if (clave.length === 1 && colHija) return colHija.name;
    return hija.columns.some((x) => x.name === c.name) ? c.name + pascal(padre.name) : c.name;
  };
  const campos = [
    { key: "name", label: t("dz.relName"), value: dzRelName(hija, padre) },
    relKindField(tipo === "ident"),
    ...relVerbFields(null),
    ...relColFields(hija, padre, clave, proponer),
    { key: "onDelete", label: t("dz.onDelete"), type: "select", options: acciones, value: "" },
    { key: "onUpdate", label: t("dz.onUpdate"), type: "select", options: acciones, value: "" },
  ];
  const vals = await askFields(t("dz.relTitle"), campos);
  if (!vals) return;
  const cols = relColsFromVals(vals, clave);
  if (!cols.length) return;
  const ident = vals.kind === "ident";
  // Ahora sí: las columnas que la hija no tenía se crean heredando las del padre.
  for (const p of cols) migrateKeyColumn(hija, p.from, padre.columns.find((c) => c.name === p.to), ident);
  applyRelKind(hija, cols, ident);
  design.relations.push({
    id: "r" + design.seq++,
    name: vals.name.trim(),
    fromTable: hija.id,
    toTable: padre.id,
    cols,
    verb: vals.verb || "",
    verbInv: vals.verbInv || "",
    onDelete: vals.onDelete,
    onUpdate: vals.onUpdate,
  });
  saveDesign();
  renderDesigner();
}

/** El mismo diálogo, para cambiar una relación que ya existe. */
async function editRelation(r) {
  const hija = dzTableById(r.fromTable);
  const padre = dzTableById(r.toTable);
  if (!hija || !padre) return;
  const acciones = dzActions();
  // El lado del padre no se toca aquí: lo decide su clave, y cambiarlo a mano
  // haría una foránea que apunta a columnas que no son clave de nadie. Para
  // enganchar otra clave se borra la relación y se vuelve a arrastrar.
  const clave = r.cols.map((p) => padre.columns.find((c) => c.name === p.to) || { name: p.to });
  const vals = await askFields(t("dz.relTitle"), [
    { key: "name", label: t("dz.relName"), value: r.name || dzRelName(hija, padre) },
    relKindField(relIsIdentifying(r)),
    ...relVerbFields(r),
    ...relColFields(hija, padre, clave, (c, i) => r.cols[i].from),
    { key: "onDelete", label: t("dz.onDelete"), type: "select", options: acciones, value: r.onDelete || "" },
    { key: "onUpdate", label: t("dz.onUpdate"), type: "select", options: acciones, value: r.onUpdate || "" },
  ]);
  if (!vals) return;
  const cols = relColsFromVals(vals, clave);
  if (!cols.length) return;
  const ident = vals.kind === "ident";
  for (const p of cols) migrateKeyColumn(hija, p.from, padre.columns.find((c) => c.name === p.to), ident);
  applyRelKind(hija, cols, ident);
  // En físico el diálogo no trae las frases, así que se conservan las que haya.
  Object.assign(r, {
    name: vals.name.trim(),
    cols,
    verb: vals.verb ?? r.verb,
    verbInv: vals.verbInv ?? r.verbInv,
    onDelete: vals.onDelete,
    onUpdate: vals.onUpdate,
  });
  saveDesign();
  renderDesigner();
}

/** Pide el nombre de un esquema nuevo y lo agrega al modelo. */
async function askNewSchema() {
  const vals = await askFields(t("dz.newSchemaTitle"), [
    { key: "name", label: t("dz.schemaName"), value: "", placeholder: "ventas" },
  ]);
  const nombre = vals && vals.name.trim();
  if (!nombre) return null;
  if (!design.schemas.includes(nombre)) design.schemas.push(nombre);
  saveDesign();
  return nombre;
}

// ── Las líneas entre tablas ──────────────────────────────────────────────────


/** El camino entre dos tarjetas, en ángulo recto como el de ERwin.
 *
 *  Una diagonal entre dos cajas cruza por encima de todo lo que haya en medio,
 *  y en un modelo de quince tablas en medio hay siempre algo. Con tramos rectos
 *  la línea va por los pasillos y se puede seguir con la vista, que es para lo
 *  único que sirve una línea en un diagrama.
 *
 *  Sale por el lado que mira al otro —el eje en el que las cajas están más
 *  separadas— y gira a medio camino. Así los dos extremos llegan de frente a su
 *  caja y la pata de gallo y la barra apuntan a donde tienen que apuntar. */
function orthoPath(ba, bb) {
  const ca = { x: ba.x + ba.w / 2, y: ba.y + ba.h / 2 };
  const cb = { x: bb.x + bb.w / 2, y: bb.y + bb.h / 2 };
  const dx = cb.x - ca.x;
  const dy = cb.y - ca.y;
  if (Math.abs(dx) >= Math.abs(dy)) {
    const p1 = { x: dx >= 0 ? ba.x + ba.w : ba.x, y: ca.y };
    const p2 = { x: dx >= 0 ? bb.x : bb.x + bb.w, y: cb.y };
    const xm = (p1.x + p2.x) / 2;
    return [p1, { x: xm, y: p1.y }, { x: xm, y: p2.y }, p2];
  }
  const p1 = { x: ca.x, y: dy >= 0 ? ba.y + ba.h : ba.y };
  const p2 = { x: cb.x, y: dy >= 0 ? bb.y : bb.y + bb.h };
  const ym = (p1.y + p2.y) / 2;
  return [p1, { x: p1.x, y: ym }, { x: p2.x, y: ym }, p2];
}

function cardBox(card) {
  return { x: card.offsetLeft, y: card.offsetTop, w: card.offsetWidth, h: card.offsetHeight };
}

/** La relación leída como una frase: «Pedido contiene Línea del pedido».
 *
 *  Son dos, una por sentido, porque las dos se leen y no significan lo mismo:
 *  el padre CONTIENE a la hija y la hija PERTENECE A al padre. En ERwin se
 *  escriben así y es lo que convierte un diagrama en algo que se puede leer en
 *  voz alta delante de quien no sabe de bases de datos. Con los nombres de la
 *  vista, que en lógico son los de negocio. */
function relPhrase(r, inversa) {
  const hija = dzTableById(r.fromTable);
  const padre = dzTableById(r.toTable);
  if (!hija || !padre) return "";
  const v = String((inversa ? r.verbInv : r.verb) || "").trim();
  if (!v) return "";
  return inversa
    ? `${tblName(hija)} ${v} ${tblName(padre)}`
    : `${tblName(padre)} ${v} ${tblName(hija)}`;
}

/** Cómo se nombra una relación al mostrarla.
 *
 *  En lógico manda la frase, si la hay: el nombre de la restricción es físico
 *  y en esa vista no dice nada a nadie. */
function relLabel(r) {
  if (dzLogical()) {
    const f = relPhrase(r, false) || relPhrase(r, true);
    if (f) return f;
  }
  const ft = dzTableById(r.fromTable);
  const tt = dzTableById(r.toTable);
  return r.name || (ft && tt ? dzRelName(ft, tt) : "");
}

/** ¿La relación IDENTIFICA a la hija?
 *
 *  Lo hace cuando la columna foránea forma parte de la clave primaria de la
 *  hija: entonces la fila no puede existir sin su padre. ERwin dibuja esas con
 *  línea continua y las demás con línea discontinua, y la diferencia se deduce
 *  del modelo sin preguntar nada. */
function relIsIdentifying(r) {
  const hija = dzTableById(r.fromTable);
  if (!hija || !r.cols.length) return false;
  // La clave entera, no una parte: si solo alguna de sus columnas está en la
  // primaria, la fila de la hija todavía necesita algo más para identificarse,
  // y eso no es una relación identificadora.
  return r.cols.every((p) => {
    const c = hija.columns.find((x) => x.name === p.from);
    return !!(c && c.pk);
  });
}

/** Escribe una frase a lo largo de la línea, cerca de `extremo`.
 *
 *  Se separa del extremo para no taparlo con la pata de gallo o la barra, y se
 *  aparta en perpendicular para no quedar encima de la propia línea. El borde
 *  del color del lienzo (`paint-order`) es lo que la deja legible cuando cruza
 *  otra línea: sin él, en un modelo con tráfico no se lee ninguna. */
function ponerFrase(svg, frase, extremo, siguiente) {
  const txt = String(frase || "").trim();
  if (!txt) return;
  const dx = siguiente.x - extremo.x;
  const dy = siguiente.y - extremo.y;
  const largo = Math.hypot(dx, dy) || 1;
  // A 26 px del extremo, o a la mitad del tramo si es más corto que eso.
  const d = Math.min(26, largo / 2);
  const ux = dx / largo;
  const uy = dy / largo;
  const el = document.createElementNS(SVGNS, "text");
  el.setAttribute("class", "dz-verb");
  // La perpendicular, para que la frase no caiga sobre la línea.
  el.setAttribute("x", extremo.x + ux * d + -uy * 9);
  el.setAttribute("y", extremo.y + uy * d + ux * 9);
  el.setAttribute("text-anchor", "middle");
  el.setAttribute("dominant-baseline", "middle");
  el.textContent = txt;
  svg.appendChild(el);
}

function drawDesignEdges() {
  const svg = document.getElementById("dz-edges");
  const canvas = document.getElementById("design-canvas");
  const zona = document.getElementById("dz-scale");
  if (!svg || !canvas || !zona) return;
  svg.textContent = "";
  // El envoltorio y no el lienzo: `scrollWidth` del lienzo ya viene ESCALADO, y
  // el SVG se dibuja en coordenadas del modelo.
  svg.setAttribute("width", zona.offsetWidth);
  svg.setAttribute("height", zona.offsetHeight);

  // Pata de gallo en el lado "muchos" y barra en el lado "uno": la notación de
  // ERwin. `markerUnits="userSpaceOnUse"` para que el grosor de la línea no
  // escale el dibujo de la punta.
  const defs = document.createElementNS(SVGNS, "defs");
  defs.innerHTML =
    '<marker id="dz-crow" viewBox="0 0 12 12" refX="0" refY="6" markerWidth="12" markerHeight="12"' +
    ' markerUnits="userSpaceOnUse" orient="auto"><path d="M0 1 L10 6 M0 6 L10 6 M0 11 L10 6" /></marker>' +
    '<marker id="dz-one" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="12" markerHeight="12"' +
    ' markerUnits="userSpaceOnUse" orient="auto"><path d="M8 1 L8 11" /></marker>';
  svg.appendChild(defs);

  for (const r of design.relations) {
    const a = zona.querySelector(`.dz-table[data-id="${r.fromTable}"]`);
    const b = zona.querySelector(`.dz-table[data-id="${r.toTable}"]`);
    if (!a || !b) continue;
    const puntos = orthoPath(cardBox(a), cardBox(b));
    const line = document.createElementNS(SVGNS, "polyline");
    line.setAttribute("points", puntos.map((p) => `${p.x},${p.y}`).join(" "));
    line.setAttribute("fill", "none");
    // La pata de gallo va en la HIJA (de donde sale la línea) y la barra en el
    // padre. Continua si la relación identifica a la hija, discontinua si no.
    line.setAttribute("marker-start", "url(#dz-crow)");
    line.setAttribute("marker-end", "url(#dz-one)");
    line.dataset.id = r.id;
    if (!relIsIdentifying(r)) line.setAttribute("class", "dz-no-id");
    if (dzSelEs("relation", r.id)) line.classList.add("sel");
    svg.appendChild(line);

    // Cada frase va pegada al extremo del que habla: la del padre junto al
    // padre y la inversa junto a la hija. Puestas en medio no se sabría cuál
    // de las dos es cuál.
    if (dzLogical()) {
      ponerFrase(svg, r.verb, puntos[3], puntos[2]);
      ponerFrase(svg, r.verbInv, puntos[0], puntos[1]);
    }
  }

  // La línea de goma de la relación que se está tirando.
  if (dzLink) {
    const goma = document.createElementNS(SVGNS, "line");
    goma.setAttribute("class", "dz-rubber");
    goma.setAttribute("x1", dzLink.from.x);
    goma.setAttribute("y1", dzLink.from.y);
    goma.setAttribute("x2", dzLink.to.x);
    goma.setAttribute("y2", dzLink.to.y);
    svg.appendChild(goma);
  }
}

/** Los colores que puede llevar una tabla.
 *
 *  Una lista cerrada y no un selector de color libre, y lo que se guarda es el
 *  NOMBRE y no el píxel. Con dos temas, un `#1b5e20` elegido sobre fondo blanco
 *  es texto negro sobre negro al pasar a oscuro; guardando «verde», cada tema
 *  lo tinñe sobre su propia superficie y se lee en los dos. Que la lista sea
 *  corta también es a propósito: el color de un diagrama sirve para agrupar, y
 *  dieciocho verdes distintos no agrupan nada. */
const DZ_COLORS = [
  { id: "", key: "dz.cNone" },
  { id: "blue", key: "dz.cBlue" },
  { id: "cyan", key: "dz.cCyan" },
  { id: "green", key: "dz.cGreen" },
  { id: "amber", key: "dz.cAmber" },
  { id: "red", key: "dz.cRed" },
  { id: "violet", key: "dz.cViolet" },
  { id: "gray", key: "dz.cGray" },
];

/** La herramienta elegida en la paleta. Con `select` el lienzo se comporta
 *  como siempre: se arrastran las tablas y se tira de las agarraderas. */
let dzTool = "select";

/** Los dibujos de la paleta. En `svg`, el cuerpo de un `<svg viewBox="0 0 20 20">`.
 *
 *  La diferencia entre identificadora y no identificadora se ve en el icono
 *  igual que se ve en el diagrama: la línea continua y la discontinua. Es la
 *  misma gramática en los dos sitios, así que no hay nada nuevo que aprender. */
const DZ_TOOLS = [
  { id: "select", key: "dz.toolSelect", svg: '<path d="M5 3l10 7-4.2 1.2L13 16l-2 .8-2.1-4.7L5 15z"/>' },
  { id: "table", key: "dz.toolTable", svg: '<rect x="3" y="4" width="14" height="12" rx="1.5"/><path d="M3 8h14"/>' },
  { id: "ident", key: "dz.toolIdent", svg: '<path d="M2 10h16"/><path d="M14 6l4 4-4 4"/>' },
  { id: "noident", key: "dz.toolNoIdent", svg: '<path d="M2 10h3M7.5 10h3M13 10h2" /><path d="M14 6l4 4-4 4"/>' },
  { id: "m2m", key: "dz.toolM2M", svg: '<path d="M3 5l14 10M3 15L17 5"/><circle cx="3" cy="5" r="1.6"/><circle cx="3" cy="15" r="1.6"/><circle cx="17" cy="5" r="1.6"/><circle cx="17" cy="15" r="1.6"/>' },
];

/** Cambia de vista. Es solo cómo se mira: no toca ni un dato del modelo. */
function setView(v) {
  design.view = v === "logical" ? "logical" : "physical";
  saveDesign();
  renderDesigner();
}

function renderViewToggle() {
  const l = document.getElementById("view-logical");
  const f = document.getElementById("view-physical");
  if (!l || !f) return;
  l.classList.toggle("active", dzLogical());
  f.classList.toggle("active", !dzLogical());
}

function dzSetTool(id) {
  dzTool = id;
  renderPalette();
  const canvas = document.getElementById("design-canvas");
  if (canvas) canvas.classList.toggle("dz-armed", id !== "select");
  renderStatus();
}

function renderPalette() {
  const caja = document.getElementById("dz-palette");
  if (!caja) return;
  caja.replaceChildren();
  for (const h of DZ_TOOLS) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "dz-tool" + (dzTool === h.id ? " active" : "");
    b.title = t(h.key);
    b.innerHTML =
      '<svg viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.6" ' +
      'stroke-linecap="round" stroke-linejoin="round">' + h.svg + "</svg>";
    b.addEventListener("click", () => dzSetTool(h.id));
    caja.appendChild(b);
  }
}

/** Lo que hay seleccionado en el árbol, o `null`. */
let dzSel = null;

/** Las tablas marcadas A LA VEZ, por id.
 *
 *  `dzSel` sigue mandando: es lo que se cuenta abajo, lo que se resalta en el
 *  árbol y lo único que puede ser una relación o un dominio. Esto es solo el
 *  puñado de tablas sobre el que actúan mover, alinear y repartir. Cuando hay
 *  una sola marcada, las dos cosas dicen lo mismo; tener DOS estados sueltos
 *  que pudieran contradecirse sería peor que tener uno que manda. */
let dzVarias = new Set();

/** Si una tabla está marcada, sea por `dzSel` o por el conjunto. */
function dzMarcada(id) {
  return dzVarias.has(id) || dzSelEs("table", id);
}

/** Las tablas marcadas de verdad, en el orden del modelo y solo las visibles:
 *  alinear algo que no se ve movería cosas a ciegas. */
function dzTablasMarcadas() {
  return dzVisible().filter((t) => dzMarcada(t.id));
}

// ── Copiar y pegar tablas ───────────────────────────────────────────────────

/** Donde viven las tablas copiadas.
 *
 *  En `localStorage` y no en una variable a secas porque lo que se quiere de
 *  copiar y pegar aqui es llevarse tablas DE UN MODELO A OTRO, y entre abrir
 *  uno y abrir el otro cabe perfectamente un cierre del programa. */
const DZ_PORTA = "schemir.portapapeles";

function dzPortaLeer() {
  try {
    const t = localStorage.getItem(DZ_PORTA);
    const p = t ? JSON.parse(t) : null;
    return p && Array.isArray(p.tables) && p.tables.length ? p : null;
  } catch {
    return null;
  }
}

/** Un nombre que no choque con los que ya hay en ese esquema.
 *
 *  Sufijo `_2`, `_3`… y no «copia de X»: el nombre fisico se escribe TAL CUAL
 *  en el `CREATE TABLE`, asi que tiene que seguir siendo un identificador. Y la
 *  cuenta es por esquema, porque dos tablas que se llaman igual en esquemas
 *  distintos no chocan: en el motor son dos tablas distintas. */
function dzNombreLibre(base, usados) {
  if (!usados.has(base)) return base;
  let n = 2;
  while (usados.has(`${base}_${n}`)) n++;
  return `${base}_${n}`;
}

/** Copia las tablas marcadas, con lo que necesitan para no llegar rotas. */
function dzCopiar() {
  const tablas = dzTablasMarcadas();
  if (!tablas.length) return;
  const dentro = new Set(tablas.map((t) => t.id));
  // Solo las relaciones con LOS DOS extremos dentro. Una con un pie fuera no se
  // puede pegar: en el otro modelo no hay a quien agarrarla, y recrear de paso
  // la tabla de enfrente seria traerse medio modelo sin que nadie lo pidiera.
  const rels = design.relations.filter((r) => dentro.has(r.fromTable) && dentro.has(r.toTable));
  const sueltas = design.relations.filter(
    (r) => dentro.has(r.fromTable) !== dentro.has(r.toTable)
  ).length;
  // Los dominios y los esquemas que usan van con ellas: una columna que apunta
  // a un dominio que en el otro modelo no existe llega coja.
  const dominios = [...new Set(tablas.flatMap((t) => t.columns.map((c) => c.domain)).filter(Boolean))]
    .map(dzDomain)
    .filter(Boolean);
  const copia = (x) => JSON.parse(JSON.stringify(x));
  const porta = {
    tables: tablas.map((t) => {
      const c = copia(t);
      // La posicion de AHORA, que dentro de un area no es la del modelo.
      const p = tblPos(t);
      c.x = p.x;
      c.y = p.y;
      return c;
    }),
    relations: copia(rels),
    domains: copia(dominios),
    schemas: [...new Set(tablas.map((t) => t.schema).filter(Boolean))],
    veces: 0,
  };
  try {
    localStorage.setItem(DZ_PORTA, JSON.stringify(porta));
  } catch {
    return;
  }
  const n = tablas.length;
  let aviso = t(n === 1 ? "dz.stCopied1" : "dz.stCopied").replace("{n}", n);
  // Que se pierden relaciones se DICE. Enterarse al pegar, viendo que faltan
  // lineas, es enterarse tarde y sin saber de que.
  if (sueltas) aviso += " \u00b7 " + t(sueltas === 1 ? "dz.stCutRel1" : "dz.stCutRels").replace("{n}", sueltas);
  setDzStatus(aviso);
}

/** Pega lo copiado en el modelo de ahora. */
function dzPegar() {
  const p = dzPortaLeer();
  if (!p) return;
  const copia = (x) => JSON.parse(JSON.stringify(x));
  // Se corre un poco en cada pegada para que la segunda no caiga encima de la
  // primera, y para que se vea de un golpe que lo pegado es otra cosa.
  const corre = 30 * (Number(p.veces) || 0) + 30;
  const mapa = new Map();
  const nuevas = [];
  for (const vieja of p.tables) {
    const n = copia(vieja);
    // Los nombres ya puestos EN SU ESQUEMA, recalculados en cada vuelta para
    // que dos copias de la misma tabla no se llamen las dos igual.
    const usados = new Set(
      design.tables.filter((x) => (x.schema || "") === (n.schema || "")).map((x) => x.name)
    );
    mapa.set(vieja.id, (n.id = "t" + design.seq++));
    n.name = dzNombreLibre(n.name, usados);
    n.x = Math.max(0, Math.round((vieja.x || 0) + corre));
    n.y = Math.max(0, Math.round((vieja.y || 0) + corre));
    design.tables.push(n);
    dzJoinArea(n);
    // Dentro de un area, la posicion es la de ESA area y no la del modelo.
    setTblPos(n, n.x, n.y);
    nuevas.push(n);
  }
  for (const vieja of p.relations) {
    const r = copia(vieja);
    r.id = "r" + design.seq++;
    r.fromTable = mapa.get(vieja.fromTable);
    r.toTable = mapa.get(vieja.toTable);
    if (!r.fromTable || !r.toTable) continue;
    // Un nombre vacio es un nombre AUTOMATICO: dejarlo vacio hace que se vuelva
    // a calcular con los nombres nuevos, que es lo que se quiere. Uno escrito a
    // mano se respeta, pero sin repetirlo.
    if (r.name) {
      const usados = new Set(design.relations.map((x) => x.name).filter(Boolean));
      r.name = dzNombreLibre(r.name, usados);
    }
    design.relations.push(r);
  }
  for (const e of p.schemas || []) if (!design.schemas.includes(e)) design.schemas.push(e);
  // Un dominio que ya existe con ese nombre NO se pisa. Pegar unas tablas no
  // puede cambiarle el tipo a columnas de otras que el usuario no ha tocado;
  // si los dos dominios no dicen lo mismo, manda el del modelo que recibe.
  let chocados = 0;
  for (const d of p.domains || []) {
    const ya = dzDomain(d.name);
    if (!ya) design.domains.push(copia(d));
    else if (JSON.stringify(ya) !== JSON.stringify(d)) chocados++;
  }
  p.veces = (Number(p.veces) || 0) + 1;
  try { localStorage.setItem(DZ_PORTA, JSON.stringify(p)); } catch {}
  // Lo pegado queda marcado: casi siempre lo primero que se hace es moverlo.
  dzVarias = new Set(nuevas.map((x) => x.id));
  dzSel = nuevas.length ? { kind: "table", id: nuevas[0].id } : null;
  saveDesign();
  renderDesigner();
  const n = nuevas.length;
  let aviso = t(n === 1 ? "dz.stPasted1" : "dz.stPasted").replace("{n}", n);
  if (chocados) aviso += " \u00b7 " + t(chocados === 1 ? "dz.stDomKept1" : "dz.stDomKept").replace("{n}", chocados);
  // Pegar de un motor a otro no convierte los tipos, igual que cambiar de motor
  // no los convierte: un `uuid` de PostgreSQL no se vuelve `uniqueidentifier`
  // solo porque ahora el modelo sea de SQL Server, porque eso seria cambiar las
  // columnas sin decirlo. El validador ya lo marca, pero se dice TAMBIEN aqui:
  // el momento de enterarse es este, y no cuando vayas a mirar los problemas.
  const ajenos = new Set(
    nuevas.flatMap((x) => x.columns).map((c) => c.type).filter((ty) => ty && !dzFind(ty))
  );
  if (ajenos.size) {
    aviso += " \u00b7 " + t(ajenos.size === 1 ? "dz.stAlien1" : "dz.stAliens")
      .replace("{n}", ajenos.size)
      .replace("{t}", [...ajenos].slice(0, 3).join(", "));
  }
  setDzStatus(aviso);
}

/** Suelta lo marcado. Se llama al CAMBIAR de modelo, no al cambiarlo.
 *
 *  Hace falta porque los ids se reparten por orden (t1, t2, t3…), asi que el
 *  modelo nuevo los reutiliza y la marca de antes se quedaba pegada a tablas
 *  que no tienen nada que ver. Deshacer no pasa por aqui a proposito: ahi es el
 *  MISMO modelo un paso atras, y perder la seleccion en cada Ctrl+Z seria
 *  perder el sitio donde estabas trabajando. */
function dzSoltarSeleccion() {
  dzVarias = new Set();
  dzSel = null;
}

/** Marca todas las tablas que se ven ahora mismo.
 *
 *  Las que se ven, no las que hay: dentro de un área temática, Ctrl+E tiene que
 *  marcar ESA área y no arrastrar tablas de otras que ni siquiera están en
 *  pantalla. */
function dzMarcarTodas() {
  const todas = dzVisible();
  if (!todas.length) return;
  dzVarias = new Set(todas.map((t) => t.id));
  dzSel = { kind: "table", id: todas[0].id };
  renderTree();
  renderStatus();
  marcarSeleccion();
}

/** Marca o desmarca una tabla sin tocar las demás (Ctrl+clic).
 *
 *  Al quitar la principal hay que pasarle el mando a otra, porque si no la
 *  tabla seguiría resaltada —`dzMarcada` mira también a `dzSel`— y el usuario
 *  habría pulsado para nada. */
function dzAlternaMarca(id) {
  if (dzMarcada(id)) {
    dzVarias.delete(id);
    if (dzSelEs("table", id)) {
      const otra = [...dzVarias][0];
      dzSel = otra ? { kind: "table", id: otra } : null;
    }
  } else {
    dzVarias.add(id);
    dzSel = { kind: "table", id };
  }
  renderTree();
  renderStatus();
  marcarSeleccion();
}

function dzSelEs(kind, id) {
  return !!dzSel && dzSel.kind === kind && dzSel.id === id;
}

/** Selecciona un objeto, lo deja a la vista en el lienzo y lo cuenta abajo. */
function dzSelect(kind, id) {
  dzSel = { kind, id };
  // Un clic normal empieza de cero: lo de antes deja de estar marcado.
  dzVarias = kind === "table" ? new Set([id]) : new Set();
  // Un area no se «selecciona»: se mira. Y llevar a una tabla que no esta en el
  // recorte de ahora significa salir del recorte, porque si no el clic no hace
  // nada visible —es lo que pasa al pulsar un problema de una tabla oculta—.
  if (kind === "area") { setArea(id); return; }
  if (kind === "table" && !dzVisible().some((x) => x.id === id)) { setArea(""); return; }
  renderTree();
  renderStatus();
  marcarSeleccion();
  if (kind === "table") {
    const card = document.querySelector(`.dz-table[data-id="${id}"]`);
    // `nearest` y no `center`: si la tabla ya se ve, no se mueve nada. Que el
    // lienzo salte cada vez que se pulsa en el árbol marea más que ayuda.
    if (card) card.scrollIntoView({ block: "nearest", inline: "nearest" });
  }
}

/** Pinta el resalte de lo seleccionado sin rehacer el lienzo entero. */
function marcarSeleccion() {
  document.querySelectorAll(".dz-table").forEach((c) => {
    c.classList.toggle("sel", dzMarcada(c.dataset.id));
  });
  document.querySelectorAll("#dz-edges polyline").forEach((p) => {
    p.classList.toggle("sel", dzSelEs("relation", p.dataset.id));
  });
}

/** Una rama del árbol: el título con su cuenta y los hijos debajo. */
/** Lo que se ha escrito en la caja de buscar, ya normalizado. */
let dzBusca = "";

/** Sin tildes y en minusculas: quien busca «articulo» tiene que encontrar
 *  «Articulo», y quien escribe deprisa no pone la tilde. */
function dzNorm(s) {
  return String(s || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();
}

function treeGroup(ul, clave, label, n, hijos, onAdd) {
  const li = document.createElement("li");
  li.className = "dz-tr-group";
  const head = document.createElement("div");
  head.className = "dz-tr-head";
  head.textContent = label;
  const cuenta = document.createElement("span");
  cuenta.className = "dz-tr-n";
  cuenta.textContent = n;
  head.appendChild(cuenta);
  if (onAdd) {
    const mas = document.createElement("button");
    mas.type = "button";
    mas.className = "dz-icon-btn dz-tr-add";
    mas.textContent = "+";
    mas.title = t("dz.domainAdd");
    mas.addEventListener("click", (e) => { e.stopPropagation(); onAdd(); });
    head.appendChild(mas);
  }
  const sub = document.createElement("ul");
  sub.className = "dz-tr-sub";
  // Abierta o cerrada se recuerda mientras dure la sesión: rehacer el árbol en
  // cada tecla no debe volver a abrir lo que se acaba de cerrar. La clave es
  // fija y no el título, que cambia al cambiar de idioma.
  // Buscando, todos abiertos: un grupo cerrado escondería justo lo que se
  // busca. No se toca lo guardado, para que al vaciar la caja vuelva como
  // estaba.
  const abierto = dzBusca ? true : dzTreeOpen[clave] !== false;
  li.classList.toggle("cerrado", !abierto);
  head.addEventListener("click", () => {
    dzTreeOpen[clave] = !abierto;
    renderTree();
  });
  li.append(head, sub);
  ul.appendChild(li);
  hijos(sub);
  if (dzBusca) {
    // La cuenta pasa a ser la de lo ENCONTRADO: decir «Tablas 40» y ensenar
    // dos es decir dos cosas distintas a la vez.
    cuenta.textContent = sub.children.length;
    if (!sub.children.length) { li.remove(); return null; }
  }
  return li;
}

const dzTreeOpen = {};

/** Una hoja del árbol: un objeto del modelo. */
/** Una fila del arbol. `extra` es texto que NO se ensena pero si se busca: los
 *  nombres de las columnas de una tabla, por ejemplo, para que buscar `email`
 *  encuentre la tabla que la tiene aunque no se llame asi.
 *
 *  El filtro esta aqui y no en cada grupo a proposito: hay seis grupos y cada
 *  uno filtrando por su cuenta serian seis sitios donde el filtro puede acabar
 *  siendo distinto. */
function treeItem(sub, kind, id, texto, onAbrir, onBorrar, color, extra) {
  if (dzBusca && !dzNorm(texto + " " + (extra || "")).includes(dzBusca)) return;
  const li = document.createElement("li");
  li.className = "dz-tr-item" + (dzSelEs(kind, id) ? " sel" : "");
  if (color) {
    // El mismo punto que la tarjeta: el árbol y el lienzo tienen que agrupar
    // igual, o el color sirve en un sitio y estorba en el otro.
    const pt = document.createElement("span");
    pt.className = "dz-tr-dot";
    pt.dataset.color = color;
    li.appendChild(pt);
  }
  const txt = document.createElement("span");
  txt.className = "dz-tr-txt";
  txt.textContent = texto;
  txt.title = texto;
  li.appendChild(txt);
  if (onBorrar) {
    const del = document.createElement("button");
    del.type = "button";
    del.className = "dz-icon-btn dz-tr-del";
    del.textContent = "\u2715";
    del.addEventListener("click", (e) => { e.stopPropagation(); onBorrar(); });
    li.appendChild(del);
  }
  // Un clic selecciona y dos abren, igual que en el lienzo: así se puede mirar
  // qué es cada cosa sin que se abra un diálogo a cada paso.
  li.addEventListener("click", () => dzSelect(kind, id));
  if (onAbrir) li.addEventListener("dblclick", onAbrir);
  sub.appendChild(li);
}

// ── Validacion del modelo ────────────────────────────────────────────────────

/** Que hay mal en el modelo, y donde.
 *
 *  La lista que ERwin saca al validar, con la diferencia que es la razon de ser
 *  de Schemir: aqui el motor y su version forman parte de la pregunta. Un
 *  `varchar` sin longitud se escribe igual de bien en cualquier parte, y SQL
 *  Server lo acepta dandole UNO, asi que la tabla se crea sin una queja y el
 *  error aparece meses despues al guardar el primer nombre. Eso no lo ve quien
 *  lee el script; lo ve quien conoce el catalogo del motor, y el catalogo ya
 *  esta cargado aqui.
 *
 *  Dos niveles y no cinco: `error` es lo que el motor va a rechazar o lo que va
 *  a guardar mal, y `aviso` es lo que funcionara pero probablemente no es lo
 *  que se queria. Mas niveles solo obligan a decidir en cual cae cada cosa.
 *
 *  Nada de esto BLOQUEA generar el script. Un disenador que no deja mirar el
 *  SQL hasta que todo este perfecto estorba justo cuando mas falta hace ver por
 *  donde va la cosa; los errores se escriben en la cabecera del script y cada
 *  uno lleva al objeto que lo tiene. */
function validateDesign() {
  const out = [];
  const motor = dzDialectLabel(design.dialect) || "";
  const target = dzTarget();
  const di = (nivel, kind, id, abrir, clave, vars) => {
    let texto = t(clave);
    for (const k of Object.keys(vars)) texto = texto.split("{" + k + "}").join(vars[k]);
    out.push({ nivel, kind, id, abrir, texto });
  };

  // ── Las tablas y sus columnas ─────────────────────────────────────────────
  const nombres = new Set();
  for (const tbl of design.tables) {
    const abrir = () => openTableEditor(tbl);
    const err = (clave, vars) => di("error", "table", tbl.id, abrir, clave, { t: tblLabel(tbl), ...vars });
    const avi = (clave, vars) => di("aviso", "table", tbl.id, abrir, clave, { t: tblLabel(tbl), ...vars });

    if (!String(tbl.name || "").trim()) err("dz.vTableNoName", {});
    // La identidad de una tabla es esquema + nombre donde hay esquemas: dos
    // `cliente` en `ventas` y en `compras` no chocan, y dos en el mismo si.
    const suya = (dz?.supports_schemas ? tblSchema(tbl) + "." : "") + String(tbl.name || "").toLowerCase();
    if (nombres.has(suya)) err("dz.vTableDup", {});
    nombres.add(suya);

    if (!tbl.columns.length) err("dz.vTableNoCols", {});
    // Sin primaria la tabla se crea, asi que es aviso y no error. Pero no puede
    // ser padre de nada y no hay forma de senalar una de sus filas: en un
    // modelo entidad-relacion es casi siempre un descuido.
    else if (!tbl.columns.some((c) => c.pk)) avi("dz.vTableNoPk", {});

    // ── Los indices de la tabla ──
    const nombresIx = new Set();
    const pk = tbl.columns.filter((c) => c.pk).map((c) => c.name);
    for (const ix of tblIndexes(tbl)) {
      const nIx = dzIxName(tbl, ix);
      if (!ix.cols.length) { err("dz.vIxEmpty", { x: nIx }); continue; }
      const falta = ix.cols.find((n) => !tbl.columns.some((c) => c.name === n));
      if (falta) err("dz.vIxCol", { x: nIx, c: falta });
      const k = nIx.toLowerCase();
      if (nombresIx.has(k)) err("dz.vIxDup", { x: nIx });
      nombresIx.add(k);
      // Un indice con las MISMAS columnas que la primaria no aporta nada: la
      // primaria ya trae el suyo, y el motor va a mantener los dos.
      if (pk.length && mismoConjunto(ix.cols, pk)) avi("dz.vIxPk", { x: nIx });
    }

    // ── Cuantos contadores caben en la tabla, y donde ──
    // Esto es ERROR y no aviso: el motor RECHAZA la tabla al crearla, y la regla
    // de la casa es que lo que el motor rechaza viaje en la cabecera del script,
    // para que quien lo copie y le falle sepa por que sin volver aqui.
    const contadores = tbl.columns.filter((c) => c.auto === "identity");
    if (dz && dz.identity_max != null && contadores.length > dz.identity_max) {
      err("dz.vAutoMany", { n: contadores.length, m: dz.identity_max, x: motor });
    }
    if (contadores.length && dz?.identity_needs_key) {
      // MySQL, error 1075. Y en InnoDB no basta con que la columna este dentro
      // de un indice: tiene que ser la PRIMERA de ese indice, asi que es eso lo
      // que se mira y no una simple pertenencia.
      const c = contadores[0];
      const encabeza = pk[0] === c.name || tblIndexes(tbl).some((ix) => ix.cols[0] === c.name);
      if (!encabeza) err("dz.vAutoKey", { c: c.name, x: dz.identity_suffix });
    }
    if (contadores.length && dz?.identity_sole_pk) {
      const c = contadores[0];
      if (pk.length !== 1 || pk[0] !== c.name) err("dz.vAutoPk", { c: c.name, x: dz.identity_suffix });
    }

    // MySQL guarda la definicion de la tabla en 2048 caracteres y la de la
    // columna en 1024, y lo que pase de ahi lo CORTA al crear la tabla sin decir
    // nada. En los otros tres no hay tope que merezca avisar.
    if (design.dialect === "mysql" && unaLinea(tbl.note).length > 2048) {
      avi("dz.vNoteLong", { x: tblLabel(tbl), n: 2048 });
    }

    // ── Las comprobaciones de la tabla ──
    const nombresChk = new Set();
    tblChecks(tbl).forEach((k, i) => {
      const nChk = dzChkName(tbl, k, i);
      const expr = String(k.expr || "").trim();
      // Aviso y no error: una comprobacion vacia no llega al script, asi que el
      // motor no la ve. Lo que pasa es que la fila esta ahi sin hacer nada, y
      // eso se dice en pantalla, no en la cabecera del SQL.
      if (!expr) { avi("dz.vChkEmpty", { x: nChk }); return; }
      const kk = nChk.toLowerCase();
      if (nombresChk.has(kk)) err("dz.vChkDup", { x: nChk });
      nombresChk.add(kk);
      // La condicion no se interpreta —es de cada motor— pero si se mira que
      // nombre AL MENOS una columna de su tabla: una que no nombra ninguna es
      // casi siempre un nombre mal escrito, y el motor la rechaza al crearla.
      const palabras = new Set(expr.toLowerCase().match(/[a-z_][a-z0-9_]*/g) || []);
      if (!tbl.columns.some((c) => palabras.has(String(c.name || "").toLowerCase()))) {
        avi("dz.vChkCol", { x: nChk });
      }
    });

    const vistas = new Set();
    for (const col of tbl.columns) {
      // En fisico la columna se nombra como la nombra el motor:
      // `dbo.pedido.nota`. En logico eso no existe —ahi son dos nombres de
      // negocio— y el punto se leeria como si «nota» fuese parte del nombre de
      // la tabla, asi que los separa un medio punto.
      const q = dzLogical()
        ? `${tblLabel(tbl)} · ${colDisplay(col)}`
        : `${tblLabel(tbl)}.${colDisplay(col)}`;
      const errC = (clave, vars) => err(clave, { q, ...vars });
      const aviC = (clave, vars) => avi(clave, { q, ...vars });

      if (!String(col.name || "").trim()) { err("dz.vColNoName", {}); continue; }
      const n = col.name.toLowerCase();
      if (vistas.has(n)) errC("dz.vColDup", {});
      vistas.add(n);

      const base = String(col.type || "").trim();
      if (!base) { errC("dz.vColNoType", {}); continue; }
      // Sin catalogo no hay nada contra lo que comprobar: el tipo es texto
      // libre y se escribe bajo la responsabilidad de quien lo escribe.
      if (!dz) continue;
      const ty = dzFind(base);
      if (!ty) { errC("dz.vTypeUnknown", { x: base, m: motor }); continue; }

      // La columna calculada. La expresion no se interpreta —es de cada
      // motor— pero sin ella la columna no vale para nada: el script saldria
      // con un `AS (NULL)`, que el motor acepta y no es lo que nadie queria.
      if (esCalc(col.auto)) {
        const ex = String(col.calc || "").trim();
        if (!ex) errC("dz.vCalcEmpty", {});
        else {
          // Que nombre AL MENOS una columna de su tabla, igual que se mira en
          // una comprobacion: una expresion que no nombra ninguna es casi
          // siempre un nombre mal escrito.
          const pal = new Set(ex.toLowerCase().match(/[a-z_][a-z0-9_]*/g) || []);
          const otras = tbl.columns.filter((o) => o !== col);
          if (!otras.some((o) => pal.has(String(o.name || "").toLowerCase()))) {
            aviC("dz.vCalcCol", {});
          }
          // Nombrarse a si misma es un ciclo: el motor lo rechaza.
          if (pal.has(n)) errC("dz.vCalcSelf", {});
        }
        // En la clave primaria solo si se guarda: el motor necesita el valor
        // escrito para indexarlo, y una virtual no lo tiene.
        if (col.pk && col.auto !== "calcStored" && design.dialect !== "postgres") {
          errC("dz.vCalcPk", {});
        }
      }

      if (ty.deprecated) aviC("dz.vTypeOld", { x: ty.name, y: ty.instead || "" });
      // La nota de la barra ya dice que ALGUN tipo exige una version mas nueva.
      // Aqui se dice cual: con quince tablas, saber que hace falta 2016 sin
      // saber por que columna no sirve de nada.
      if (target && dzNewer(ty.since, target)) {
        errC("dz.vTypeTooNew", { x: ty.name, r: ty.since.label, v: target.label });
      }

      // El valor por defecto. La expresion no se interpreta, pero dos cosas se
      // ven sin interpretarla: que el valor no tenga dos dueños —esto solo pasa
      // con un XML de fuera, porque en pantalla la casilla no se deja escribir—
      // y el descuido clasico, el texto sin comillas. `DEFAULT A` en una columna
      // de texto no guarda la letra A: el motor busca una columna llamada A y
      // falla, o peor, la encuentra.
      if (design.dialect === "mysql" && unaLinea(col.note).length > 1024) {
        aviC("dz.vNoteLong", { x: q, n: 1024 });
      }

      const porDefecto = String(col.def || "").trim();
      if (porDefecto && col.auto) aviC("dz.vDefAuto", {});
      if (
        porDefecto && !col.auto && ty.category === "text" &&
        /^[A-Za-z_][A-Za-z0-9_]*$/.test(porDefecto) &&
        !/^(null|true|false|current_timestamp|current_date|current_time|current_user|user)$/i.test(porDefecto)
      ) {
        aviC("dz.vDefQuote", { x: porDefecto });
      }

      const a = String(col.a ?? "").trim();
      const b = String(col.b ?? "").trim();
      const args = ty.args || { kind: "plain" };
      const kind = args.kind || "plain";

      if (kind === "plain") {
        if (a || b) errC("dz.vArgNone", { x: ty.name });
      } else if (kind === "length" || kind === "precision") {
        if (b) errC("dz.vArg1", { x: ty.name });
        const esMax = !!args.supports_max && a.toLowerCase() === "max";
        if (!a) {
          // `optional` lo dice el catalogo motor por motor: en SQL Server
          // `varchar` sin longitud es un error silencioso y en PostgreSQL es
          // legitimo y significa «sin limite».
          if (!args.optional) errC("dz.vArgNeeded", { x: ty.name });
        } else if (!esMax) {
          const v = Number(a);
          if (!Number.isInteger(v) || v < 1) errC("dz.vArgNotNum", { a });
          else if (v > args.max) errC("dz.vArgMax", { x: ty.name, a, n: args.max });
        }
      } else if (kind === "precision_scale") {
        const p = a ? Number(a) : args.precision;
        const e = b ? Number(b) : args.scale;
        if (!Number.isInteger(p) || p < 1 || p > args.max_precision) {
          errC("dz.vArgMax", { x: ty.name, a: a || String(p), n: args.max_precision });
        } else if (!Number.isInteger(e) || e < 0 || e > p) {
          errC("dz.vScale", { b: b || String(e), a: String(p) });
        }
      }
    }
  }

  // MySQL acepta las comprobaciones desde siempre y solo las HACE CUMPLIR desde
  // 8.0.16 (MariaDB desde 10.2.1): antes las guardaba sin aplicarlas, que es
  // peor que no tenerlas, porque el modelo dice una cosa y la base hace otra. Se
  // avisa UNA vez por modelo y no por tabla: es una propiedad del motor, y
  // repetida en quince tablas dejaria de leerse.
  if (design.dialect === "mysql") {
    const conChk = design.tables.find((tbl) => tblChecks(tbl).some((k) => String(k.expr || "").trim()));
    if (conChk) {
      di("aviso", "table", conChk.id, () => openTableEditor(conChk), "dz.vChkMy", { t: tblLabel(conChk) });
    }
  }

  // ── Las relaciones ────────────────────────────────────────────────────────
  for (const r of design.relations) {
    const hija = dzTableById(r.fromTable);
    const padre = dzTableById(r.toTable);
    const abrir = () => editRelation(r);
    const err = (clave, vars) => di("error", "relation", r.id, abrir, clave, { n: relLabel(r), ...vars });
    const avi = (clave, vars) => di("aviso", "relation", r.id, abrir, clave, { n: relLabel(r), ...vars });
    if (!hija || !padre) { err("dz.vRelLost", {}); continue; }

    // La foranea tiene que apuntar a la clave COMPLETA del padre. El motor
    // rechaza una que apunte a media clave o a una columna que no es clave de
    // nadie, porque nada garantiza que ese valor sea unico; y Schemir no modela
    // UNIQUE todavia, asi que la primaria es la unica candidata que puede
    // haber. Al arrastrar sale bien por construccion: esto caza lo que se haya
    // tocado despues a mano o lo que llegue de un XML ajeno.
    const pkPadre = padre.columns.filter((c) => c.pk).map((c) => c.name);
    if (!pkPadre.length) err("dz.vRelNoKey", { t: tblLabel(padre) });
    else if (!mismoConjunto(r.cols.map((p) => p.to), pkPadre)) {
      err("dz.vRelKey", { t: tblLabel(padre), k: pkPadre.join(", ") });
    }

    // Una foranea sin indice en la HIJA es el fallo de rendimiento clasico: el
    // padre tiene el suyo porque es su clave, y la hija no tiene ninguno, asi
    // que cada borrado del padre y cada join recorren la tabla entera. Vale
    // cualquier indice que EMPIECE por esas columnas, y tambien la primaria si
    // empieza por ellas —que es lo que pasa en una relacion identificadora—.
    const fkCols2 = r.cols.map((p) => p.from);
    const pkHija = hija.columns.filter((c) => c.pk).map((c) => c.name);
    if (!empiezaPor(pkHija, fkCols2) && !tblIndexes(hija).some((ix) => empiezaPor(ix.cols, fkCols2))) {
      avi("dz.vFkNoIx", { t: tblLabel(hija) });
    }

    for (const p of r.cols) {
      const ch = hija.columns.find((c) => c.name === p.from);
      const pa = padre.columns.find((c) => c.name === p.to);
      if (!ch) { err("dz.vRelNoCol", { t: tblLabel(hija), c: p.from }); continue; }
      if (!pa) { err("dz.vRelNoCol", { t: tblLabel(padre), c: p.to }); continue; }
      // Los dos lados, el MISMO tipo. La migracion de atributos hace nacer la
      // columna de la hija con el tipo del padre, asi que una diferencia aqui
      // es siempre algo que se cambio despues: la columna de la hija ya
      // existia y se eligio esa, o alguien le cambio el tipo a una de las dos.
      if (fullType(ch).toLowerCase() !== fullType(pa).toLowerCase()) {
        err("dz.vRelType", { c: colDisplay(ch), x: fullType(ch), pc: colDisplay(pa), px: fullType(pa) });
      }
      // Heredada y generada a la vez: el motor le pondria su propio valor en
      // vez del del padre, y la foranea fallaria en el primer INSERT.
      if (ch.auto) avi("dz.vRelAuto", { c: colDisplay(ch) });
    }
  }

  // ── Los dominios ──────────────────────────────────────────────────────────
  // Un dominio que nadie usa no da error en ninguna columna, pero al cambiar de
  // motor se queda con el tipo del anterior y espera ahi a que alguien lo use.
  for (const d of design.domains || []) {
    // Una regla que no nombra `VALUE` no se aplica a la columna: se escribiria
    // tal cual en cada tabla que use el dominio, y o no compila o compila
    // comprobando otra cosa. Es AVISO y no error porque podria ser a proposito
    // —una condicion que no mira el valor, como `1 = 1`—, y porque el motor la
    // va a aceptar: el que se equivoca aqui es el modelo, no el SQL.
    const ck = String(d.check || "").trim();
    if (ck && !/(^|[^A-Za-z0-9_])VALUE([^A-Za-z0-9_]|$)/i.test(ck)) {
      di("aviso", "domain", d.name, () => openDomainEditor(d), "dz.vDomNoValue", { d: d.name });
    }
    if (!dz || !String(d.type || "").trim() || dzFind(d.type)) continue;
    di("aviso", "domain", d.name, () => openDomainEditor(d), "dz.vDomType", { d: d.name, x: d.type, m: motor });
  }

  return out;
}

/** El árbol de objetos del modelo, el Model Explorer de ERwin.
 *
 *  Con quince tablas el lienzo deja de servir para saber qué hay: hay que
 *  buscar la caja con la vista. El árbol dice de un vistazo qué contiene el
 *  modelo y lleva a cada cosa. Las relaciones viven aquí, donde ERwin las
 *  pone, y no en una lista aparte debajo del lienzo. */
function renderTree() {
  const ul = document.getElementById("dz-tree-list");
  if (!ul) return;
  ul.innerHTML = "";

  // El arbol es el explorador de LO QUE SE MIRA: con un area activa ensena sus
  // tablas y sus relaciones, no las del modelo entero. Lo que se mira lo dice
  // el desplegable de la barra, que no se desplaza con el panel.
  const aVista = dzVisible();
  const relVista = dzVisibleRels();
  treeGroup(ul, "tables", t("dz.treeTables"), aVista.length, (sub) => {
    for (const tbl of aVista) {
      treeItem(sub, "table", tbl.id, tblLabel(tbl), () => openTableEditor(tbl), () => {
        // Dentro de un area, quitar es quitar DEL AREA. El area es una vista y
        // la tabla sigue en el modelo: borrarla entera desde un recorte seria
        // borrar lo que no se esta mirando.
        const ar = dzArea();
        if (ar) {
          ar.tables = ar.tables.filter((x) => x !== tbl.id);
          delete ar.pos[tbl.id];
          saveDesign();
          renderDesigner();
          return;
        }
        if (!confirm(t("dz.delTable") + ": " + tblLabel(tbl) + "?")) return;
        dropTableFromAreas(tbl.id);
        design.tables = design.tables.filter((x) => x.id !== tbl.id);
        design.relations = design.relations.filter((r) => r.fromTable !== tbl.id && r.toTable !== tbl.id);
        if (dzSelEs("table", tbl.id)) dzSel = null;
        saveDesign();
        renderDesigner();
      }, tbl.color, tbl.columns.map((c) => c.name + " " + (c.logical || "")).join(" "));
    }
  });

  treeGroup(ul, "rels", t("dz.treeRels"), relVista.length, (sub) => {
    for (const r of relVista) {
      const ft = dzTableById(r.fromTable);
      const tt = dzTableById(r.toTable);
      if (!ft || !tt) continue;
      treeItem(sub, "relation", r.id, relLabel(r), () => editRelation(r), () => {
        design.relations = design.relations.filter((x) => x.id !== r.id);
        if (dzSelEs("relation", r.id)) dzSel = null;
        saveDesign();
        renderDesigner();
      });
    }
  });

  treeGroup(ul, "naming", t("dz.naming"), (design.naming?.words || []).length, (sub) => {
    for (const w of design.naming?.words || []) {
      const texto = w.to ? `${w.from} \u2192 ${w.to}` : `${w.from} \u00b7 ${t("dz.nmDrop")}`;
      treeItem(sub, "nmword", w.from, texto, () => openNamingEditor(), () => {
        if (!confirm(t("dz.nmWordDel").replace("{t}", w.from))) return;
        design.naming.words = design.naming.words.filter((x) => x !== w);
        saveDesign();
        renderDesigner();
      });
    }
  }, () => openNamingEditor());

  treeGroup(ul, "areas", t("dz.areas"), (design.areas || []).length, (sub) => {
    for (const a of design.areas || []) {
      // Un clic en un area es MIRARLA: un area no es un objeto del modelo sino
      // un recorte de el, y lo unico que se hace con un recorte es ponerselo
      // delante. Doble clic abre que tablas lleva.
      treeItem(sub, "area", a.name, a.name, () => openAreaEditor(a), () => {
        if (!confirm(t("dz.areaDel").replace("{t}", a.name))) return;
        design.areas = design.areas.filter((x) => x !== a);
        if (design.area === a.name) design.area = "";
        saveDesign();
        renderDesigner();
      });
    }
  }, () => openAreaEditor(null));

  treeGroup(ul, "domains", t("dz.domains"), (design.domains || []).length, (sub) => {
    for (const d of design.domains || []) {
      treeItem(sub, "domain", d.name, dzDomainLabel(d), () => openDomainEditor(d), () => {
        if (!confirm(t("dz.domainDel").replace("{t}", d.name))) return;
        // Quitar el dominio no toca el tipo de nadie: solo el vínculo, y de eso
        // ya se encarga `applyDomains` al no encontrarlo.
        design.domains = design.domains.filter((x) => x !== d);
        if (dzSelEs("domain", d.name)) dzSel = null;
        saveDesign();
        renderDesigner();
      });
    }
  }, () => openDomainEditor(null));

  if (dz?.supports_schemas) {
    const esquemas = dzSchemas();
    treeGroup(ul, "schemas", t("dz.treeSchemas"), esquemas.length, (sub) => {
      for (const e of esquemas) treeItem(sub, "schema", e, e, null, null);
    });
  }

  // Los problemas van al final y SOLO si hay alguno: una rama que anuncia cero
  // problemas en todos los modelos deja de leerse, y entonces tampoco se lee el
  // dia que marca tres. Que la rama exista ya es el aviso.
  const problemas = validateDesign();
  if (problemas.length) {
    const errores = problemas.filter((p) => p.nivel === "error");
    const avisos = problemas.filter((p) => p.nivel !== "error");
    const filas = (sub, lista) => {
      for (const p of lista) {
        // Un clic lleva al objeto que tiene el problema y dos lo abren para
        // arreglarlo: ver el problema y llegar a el son el mismo gesto.
        treeItem(sub, p.kind, p.id, p.texto, p.abrir, null);
        // El nivel se marca en la fila ya hecha: `treeItem` sirve a todo el
        // arbol y no tiene por que saber que existen los problemas.
        sub.lastElementChild.classList.add("dz-tr-" + p.nivel);
      }
    };
    const gIssues = treeGroup(ul, "issues", t("dz.issues"), problemas.length, (sub) => {
      // Dos ramas SOLO cuando hay de los dos: con un solo nivel, una rama que
      // envuelve a todas no separa nada y solo anade un clic. Con los dos, tres
      // errores de verdad no pueden quedar enterrados bajo doscientos consejos.
      if (errores.length && avisos.length) {
        treeGroup(sub, "issues-err", t("dz.issuesErr"), errores.length, (s2) => filas(s2, errores));
        sub.lastElementChild.classList.add("dz-tr-g-error");
        treeGroup(sub, "issues-warn", t("dz.issuesWarn"), avisos.length, (s2) => filas(s2, avisos));
        sub.lastElementChild.classList.add("dz-tr-g-aviso");
      } else {
        filas(sub, problemas);
      }
    });
    const peor = problemas.some((p) => p.nivel === "error") ? "error" : "aviso";
    // Lo que devuelve el grupo y no el ultimo hijo de la lista: buscando, un
    // grupo sin coincidencias se quita, y el ultimo pasaria a ser otro.
    if (gIssues) gIssues.classList.add("dz-tr-g-" + peor);
  }

  if (dzBusca && !ul.children.length) {
    const nada = document.createElement("li");
    nada.className = "dz-tr-nada";
    nada.textContent = t("dz.findNone");
    ul.appendChild(nada);
  }
}

// ── Buscar en el modelo ─────────────────────────────────────────────────────
// Filtra el arbol, que ya es el explorador del modelo. Pulsar un resultado lo
// selecciona y `dzSelect` lleva el lienzo hasta el, asi que buscar y llegar
// son el mismo gesto y no hizo falta una lista de resultados aparte.
(function montarBuscador() {
  const caja = document.getElementById("dz-find");
  if (!caja) return;
  caja.addEventListener("input", () => {
    dzBusca = dzNorm(caja.value.trim());
    // Solo el arbol: el lienzo no se filtra. Esconder tablas del lienzo al
    // escribir dejaria relaciones colgando de cajas que no estan.
    renderTree();
  });
  caja.addEventListener("keydown", (e) => {
    if (e.key !== "Escape") return;
    e.stopPropagation();
    caja.value = "";
    dzBusca = "";
    renderTree();
    caja.blur();
  });
})();

document.addEventListener("keydown", (e) => {
  if (!(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== "f") return;
  const d = document.getElementById("designer");
  if (!d || d.hidden) return;
  if (document.querySelector(".dz-modal-back")) return;
  const caja = document.getElementById("dz-find");
  if (!caja) return;
  // El panel puede estar escondido: buscar con la caja invisible no serviria
  // de nada, asi que se ensena antes.
  const aside = document.querySelector(".dz-tree");
  if (aside && aside.hidden) dzTogglePanel();
  e.preventDefault();
  caja.focus();
  caja.select();
});

/** La barra de abajo: qué hay seleccionado, o de qué tamaño es el modelo. */
function renderStatus() {
  const el = document.getElementById("dz-status");
  if (!el) return;
  const plural = (n, uno, varios) => (n === 1 ? t(uno) : t(varios).replace("{n}", n));

  // Con varias marcadas, lo que importa es cuántas son: los datos de una sola
  // de ellas no dicen nada del grupo.
  const marcadas = dzTablasMarcadas();
  if (marcadas.length > 1) {
    el.textContent = t("dz.stMarked").replace("{n}", marcadas.length);
    return;
  }
  if (dzSel && dzSel.kind === "table") {
    const tbl = dzTableById(dzSel.id);
    if (tbl) {
      const rels = design.relations.filter((r) => r.fromTable === tbl.id || r.toTable === tbl.id).length;
      el.textContent = `${tblLabel(tbl)} \u00b7 ${plural(tbl.columns.length, "dz.stCol1", "dz.stCols")} \u00b7 ${plural(rels, "dz.stRel1", "dz.stRels")}`;
      return;
    }
  }
  if (dzSel && dzSel.kind === "relation") {
    const r = design.relations.find((x) => x.id === dzSel.id);
    const ft = r && dzTableById(r.fromTable);
    const tt = r && dzTableById(r.toTable);
    if (ft && tt) {
      // En lógico, la frase entera y las dos direcciones: es lo que se lee en
      // voz alta. Las columnas y las acciones son físicas y se ven en físico.
      if (dzLogical()) {
        const frases = [relPhrase(r, false), relPhrase(r, true)].filter(Boolean);
        el.textContent = frases.length ? frases.join("  \u00b7  ") : relLabel(r);
        return;
      }
      const lado = (l) => (l.length > 1 ? `(${l.join(", ")})` : l[0]);
      const acciones = [r.onDelete ? "ON DELETE " + r.onDelete : "", r.onUpdate ? "ON UPDATE " + r.onUpdate : ""].filter(Boolean).join(" \u00b7 ");
      el.textContent =
        `${r.name ? r.name + ": " : ""}${tblPhys(ft)}.${lado(r.cols.map((p) => p.from))} \u2192 ` +
        `${tblPhys(tt)}.${lado(r.cols.map((p) => p.to))}${acciones ? "  " + acciones : ""}`;
      return;
    }
  }
  if (dzSel && dzSel.kind === "domain") {
    const d = dzDomain(dzSel.id);
    if (d) {
      const n = dzDomainUses(d.name);
      el.textContent =
        dzDomainLabel(d) + " \u00b7 " +
        (n === 0 ? t("dz.domainFree") : n === 1 ? t("dz.domainUsed1") : t("dz.domainUsed").replace("{n}", n));
      return;
    }
  }
  if (dzTool !== "select") {
    const h = DZ_TOOLS.find((x) => x.id === dzTool);
    el.textContent = t(h.key) + (dzTool === "table" ? "" : " \u00b7 " + t("dz.toolHint"));
    return;
  }
  if (!design.tables.length) { el.textContent = t("dz.treeEmpty"); return; }
  // La cuenta de problemas, cuando hay: el panel del arbol se puede desplazar y
  // la barra no, asi que es el unico sitio que esta siempre a la vista.
  // La validacion es del MODELO, no del recorte: un problema en una tabla que
  // ahora no se ve rompe el script igual.
  // Separados, y no sumados en una sola cifra de «problemas». La regla del
  // proyecto es que un ERROR es lo que el motor va a rechazar y un AVISO es un
  // consejo de modelado, y la barra tiraba esa distincion justo donde mas
  // importa: un modelo con cero errores y 197 avisos de indice anunciaba «197
  // problemas», que se lee como que hay 197 cosas rotas y no hay ninguna.
  const todos = validateDesign();
  const nErr = todos.filter((p) => p.nivel === "error").length;
  const nAvi = todos.length - nErr;
  const trozos = [];
  if (nErr) trozos.push(plural(nErr, "dz.stError1", "dz.stErrors"));
  if (nAvi) trozos.push(plural(nAvi, "dz.stWarn1", "dz.stWarns"));
  const cola = trozos.length ? " \u00b7 " + trozos.join(" \u00b7 ") : "";
  const ar = dzArea();
  const nT = dzVisible().length;
  const nR = dzVisibleRels().length;
  const fuera = dzOutRels().length;
  // El nombre del area delante: es el «estas aqui» de la pantalla.
  // El zoom solo se nombra cuando no esta al 100 %: una barra que repite
  // «100 %» en todos los modelos deja de leerse, y entonces tampoco se lee el
  // dia que pone 50 % y uno se pregunta por que ve las letras pequenas.
  const lupa = dzZoom === 1 ? "" : " \u00b7 " + Math.round(dzZoom * 100) + "%";
  const cabeza = ar ? ar.name + " \u00b7 " : "";
  const sale = fuera ? " \u00b7 " + plural(fuera, "dz.areaOut1", "dz.areaOut") : "";
  if (dzLogical()) {
    el.textContent =
      cabeza + t("dz.viewLogicalHint") + " \u00b7 " +
      `${plural(nT, "dz.stTable1", "dz.stTables")} \u00b7 ` +
      plural(nR, "dz.stRel1", "dz.stRels") + sale + cola + lupa;
    return;
  }
  el.textContent =
    cabeza +
    `${plural(nT, "dz.stTable1", "dz.stTables")} \u00b7 ` +
    `${plural(nR, "dz.stRel1", "dz.stRels")}${sale}${cola}${lupa} \u00b7 ${t("dz.relHint")}`;
}


// ── Exportadores ─────────────────────────────────────────────────────────────
/** Las columnas de un lado de la clave foránea, entrecomilladas y separadas por
 *  comas: `[a], [b]`. Sirve igual para una clave de una columna que para una
 *  compuesta, que es toda la diferencia entre las dos en el SQL. */
function fkCols(r, lado, q) {
  return r.cols.map((p) => q(p[lado])).join(", ");
}

function dzQuote(dialect, s) {
  if (dialect === "sqlserver") return `[${String(s).replace(/]/g, "]]")}]`;
  // MySQL / MariaDB: acento grave, duplicado para escaparlo.
  if (dialect === "mysql") return `\`${String(s).replace(/`/g, "``")}\``;
  return `"${String(s).replace(/"/g, '""')}"`;
}

function designToSql(dialect) {
  const q = (s) => dzQuote(dialect, s);
  const conEsquemas = !!dz?.supports_schemas;
  const qt = (tbl) => {
    const s = tblSchema(tbl);
    return conEsquemas && s ? `${q(s)}.${q(tbl.name)}` : q(tbl.name);
  };

  let out = "-- Modelo generado por el diseñador de Schemir\n";
  const req = dzRequired();
  const target = dzTarget();
  if (req) {
    out += `-- Motor: ${dzDialectLabel(dialect)} ${req.label} o superior\n`;
    if (target && dzNewer(req, target)) {
      out += `-- AVISO: el objetivo elegido es ${target.label}, pero algún tipo exige ${req.label}.\n`;
    }
  }
  // Los errores, en la cabecera: si alguien copia este script y el motor lo
  // rechaza, el propio script dice por que. Solo los errores; un aviso es un
  // consejo de modelado y su sitio es la pantalla.
  for (const p of validateDesign()) {
    if (p.nivel === "error") out += `-- ERROR: ${p.texto}\n`;
  }
  out += "\n";

  // Los esquemas, antes que las tablas que van dentro. El de por defecto del
  // motor (dbo, public) ya existe: no se crea.
  const esquemas = conEsquemas
    ? [...new Set(design.tables.map(tblSchema))].filter((s) => s && s !== dz.default_schema).sort()
    : [];
  for (const s of esquemas) {
    // En SQL Server CREATE SCHEMA tiene que ser la primera sentencia de su
    // lote, así que va dentro de un EXEC para poder condicionarla.
    out += dialect === "sqlserver"
      ? `IF SCHEMA_ID(N'${s.replace(/'/g, "''")}') IS NULL EXEC(N'CREATE SCHEMA ${q(s)}');\n`
      : `CREATE SCHEMA IF NOT EXISTS ${q(s)};\n`;
  }
  if (esquemas.length) out += "\n";

  for (const tbl of design.tables) {
    // SQLite solo admite AUTOINCREMENT pegado a `INTEGER PRIMARY KEY`: dentro
    // de la columna y sin una cláusula PRIMARY KEY aparte.
    const pkCols = tbl.columns.filter((c) => c.pk);
    const sqliteInline = dialect === "sqlite" && pkCols.length === 1 && pkCols[0].auto === "identity";
    const lines = tbl.columns.map((c) => colDdl(dialect, c, q, sqliteInline && c === pkCols[0]));
    if (pkCols.length && !sqliteInline) lines.push(`    PRIMARY KEY (${pkCols.map((c) => q(c.name)).join(", ")})`);
    // Las comprobaciones detras de la primaria y delante de las foraneas, que
    // es el orden en que se leen: primero quien es la fila, luego que valores
    // admite y al final a quien apunta. Se escriben igual en los cuatro
    // motores, asi que no hay nada que ramificar.
    tblChecks(tbl).forEach((k, i) => {
      const expr = String(k.expr || "").trim();
      if (expr) lines.push(`    CONSTRAINT ${q(dzChkName(tbl, k, i))} CHECK (${expr})`);
    });
    // Y las que vienen del dominio de cada columna. Ninguno de los cuatro
    // motores sabe que el dominio existe —solo PostgreSQL tiene CREATE DOMAIN,
    // y aun ahi el disenador no lo crea—, asi que la regla se escribe donde SI
    // la entienden los cuatro: en la tabla.
    for (const k of dzDomChecks(tbl, q)) {
      if (k.expr.trim()) lines.push(`    CONSTRAINT ${q(k.name)} CHECK (${k.expr})`);
    }
    // SQLite no sabe agregar una foránea con ALTER TABLE: va dentro.
    if (dialect === "sqlite") {
      for (const r of design.relations.filter((x) => x.fromTable === tbl.id)) {
        const tt = dzTableById(r.toTable);
        if (tt) lines.push(`    CONSTRAINT ${q(r.name || dzRelName(tbl, tt))} FOREIGN KEY (${fkCols(r, "from", q)}) REFERENCES ${qt(tt)} (${fkCols(r, "to", q)})${fkActions(r)}`);
      }
    }
    // Cada motor guarda la definicion en un sitio. MySQL, detras del parentesis
    // del CREATE TABLE. SQLite no tiene donde guardarla, pero conserva el TEXTO
    // del CREATE TABLE tal cual en `sqlite_master`, asi que un comentario de SQL
    // sobrevive ahi: es lo mas parecido a documentar que ese motor permite.
    // PostgreSQL y SQL Server la quieren en una sentencia aparte, y esas van al
    // final porque necesitan la tabla ya creada.
    const nt = unaLinea(tbl.note);
    const cabeza = nt && dialect === "sqlite" ? `-- ${nt}\n` : "";
    const cola = nt && dialect === "mysql" ? ` COMMENT=${dzLit(nt)}` : "";
    out += `${cabeza}CREATE TABLE ${qt(tbl)} (\n${lines.join(",\n")}\n)${cola};\n\n`;
  }

  if (dialect !== "sqlite") {
    for (const r of design.relations) {
      const ft = dzTableById(r.fromTable);
      const tt = dzTableById(r.toTable);
      if (!ft || !tt) continue;
      out += `ALTER TABLE ${qt(ft)} ADD CONSTRAINT ${q(r.name || dzRelName(ft, tt))} FOREIGN KEY (${fkCols(r, "from", q)}) REFERENCES ${qt(tt)} (${fkCols(r, "to", q)})${fkActions(r)};\n`;
    }
  }

  // Los indices al final, despues de las foraneas. `CREATE [UNIQUE] INDEX x ON
  // t (a, b)` se escribe igual en los cuatro motores, asi que no hay nada que
  // ramificar aqui; lo que cada uno anade por su cuenta —el INCLUDE de SQL
  // Server, los indices parciales de PostgreSQL— no se modela todavia.
  const indices = design.tables.flatMap((tbl) =>
    tblIndexes(tbl)
      .filter((ix) => ix.cols.length && ix.cols.every((n) => tbl.columns.some((c) => c.name === n)))
      .map((ix) => ({ tbl, ix })));
  if (indices.length) {
    out += "\n";
    for (const { tbl, ix } of indices) {
      // Cada columna con su sentido, y las incluidas y el filtro solo donde
      // el motor los tiene. En los demas se callan: escribir una incluida
      // como columna de la clave daria OTRO indice.
      const clave = ix.cols
        .map((c, i) => (dz?.index_desc && ixDesc(ix, i) ? `${q(c)} DESC` : q(c)))
        .join(", ");
      const incl =
        dz?.index_include && ixInclude(ix).length
          ? ` INCLUDE (${ixInclude(ix).map(q).join(", ")})`
          : "";
      const filtro = dz?.index_filter && ix.filter ? ` WHERE ${ix.filter}` : "";
      out += `CREATE ${ix.unique ? "UNIQUE " : ""}INDEX ${q(dzIxName(tbl, ix))} ON ${qt(tbl)} (${clave})${incl}${filtro};\n`;
    }
  }

  // Las definiciones de PostgreSQL y SQL Server, lo ultimo de todo: son
  // sentencias aparte y necesitan la tabla ya creada. PostgreSQL tiene una
  // sentencia para esto; SQL Server lo guarda como propiedad extendida, que es
  // larga de escribir pero es donde la va a buscar SSMS y lo que escribe SSDT.
  // El texto va entero, con sus saltos de linea: un literal de SQL los admite y
  // una definicion de tabla es un parrafo.
  if (dialect === "postgres" || dialect === "sqlserver") {
    const esq = (tbl) => tblSchema(tbl) || (dz ? dz.default_schema : "");
    const propiedad = (tbl, texto, col) =>
      `EXEC sp_addextendedproperty @name = N'MS_Description', @value = N${dzLit(texto)},\n` +
      `  @level0type = N'SCHEMA', @level0name = N${dzLit(esq(tbl))},\n` +
      `  @level1type = N'TABLE',  @level1name = N${dzLit(tbl.name)}` +
      (col ? `,\n  @level2type = N'COLUMN', @level2name = N${dzLit(col)};` : ";");
    const notas = [];
    for (const tbl of design.tables) {
      const nt = String(tbl.note || "").trim();
      if (nt) {
        notas.push(dialect === "postgres"
          ? `COMMENT ON TABLE ${qt(tbl)} IS ${dzLit(nt)};`
          : propiedad(tbl, nt, null));
      }
      for (const c of tbl.columns) {
        const nc = unaLinea(c.note);
        if (!nc) continue;
        notas.push(dialect === "postgres"
          ? `COMMENT ON COLUMN ${qt(tbl)}.${q(c.name)} IS ${dzLit(nc)};`
          : propiedad(tbl, nc, c.name));
      }
    }
    if (notas.length) out += "\n" + notas.join("\n") + "\n";
  }
  return out;
}

/** Una columna tal como va dentro del CREATE TABLE.
 *
 *  El orden de las piezas no es el mismo en todos los motores: MySQL documenta
 *  el AUTO_INCREMENT DETRÁS del NOT NULL, mientras que SQL Server y PostgreSQL
 *  lo escriben pegado al tipo. */
function colDdl(dialect, c, q, pkInline) {
  const tipo = fullType(c) || "TEXT";
  // Una columna calculada es otra cosa: no lleva ni nulabilidad ni valor por
  // defecto —no tiene valor propio que pueda faltar, y un DEFAULT ahi es un
  // error de sintaxis en los cuatro— asi que sale por aqui y no pasa por el
  // armado de abajo.
  if (esCalc(c.auto)) {
    const expr = String(c.calc || "").trim() || "NULL";
    const envuelta = expr.startsWith("(") && expr.endsWith(")") ? expr : `(${expr})`;
    const guardada = c.auto === "calcStored" ? dzCalcKeyword(c.auto) : "";
    // SQL Server no quiere el tipo: lo deduce de la expresion y ponerlo falla.
    // PostgreSQL exige el STORED, que alli no es opcional.
    const partes = dialect === "sqlserver"
      ? [q(c.name), "AS", envuelta, guardada]
      : dialect === "postgres"
        ? [q(c.name), tipo, "GENERATED ALWAYS AS", envuelta, "STORED"]
        : [q(c.name), tipo, "GENERATED ALWAYS AS", envuelta, guardada || "VIRTUAL"];
    let l = "    " + partes.filter(Boolean).join(" ");
    const n = unaLinea(c.note);
    if (n && dialect === "mysql") l += " COMMENT " + dzLit(n);
    return l;
  }
  const contador = c.auto === "identity" && dz ? dz.identity_suffix : "";
  // El valor por defecto sale de UN solo sitio: el generador de uuid lo trae
  // puesto, y si no hay generador vale el que se haya escrito a mano. Nunca los
  // dos, porque un generador ya decide el valor y el motor rechazaria las dos
  // clausulas juntas en la misma columna.
  const escrito = String(c.def || "").trim();
  const porDefecto =
    c.auto === "uuid" && dz && dz.uuid_default ? "DEFAULT " + dz.uuid_default
    : !c.auto && escrito ? "DEFAULT " + escrito
    : "";
  // Ni una columna de la clave primaria ni un contador pueden admitir nulos:
  // el motor rechazaría el CREATE TABLE.
  const nulo = c.pk || c.nn || c.auto === "identity" ? "NOT NULL" : "NULL";
  const partes = pkInline
    ? [q(c.name), tipo, "PRIMARY KEY", contador, nulo]
    : dialect === "mysql"
      ? [q(c.name), tipo, nulo, porDefecto, contador]
      : [q(c.name), tipo, contador, nulo, porDefecto];
  let linea = "    " + partes.filter(Boolean).join(" ");
  const nota = unaLinea(c.note);
  if (nota && dialect === "mysql") linea += " COMMENT " + dzLit(nota);
  // En SQLite el comentario va DELANTE y en su propia linea, no detras: las
  // columnas se unen con una coma al final, y un `-- ...` al final de la linea
  // se comeria esa coma y partiria el CREATE TABLE en dos.
  else if (nota && dialect === "sqlite") linea = `    -- ${nota}\n` + linea;
  return linea;
}

/** Las cláusulas ON DELETE / ON UPDATE, solo cuando dicen algo: NO ACTION es
 *  lo que el motor hace de todos modos. */
function fkActions(r) {
  let s = "";
  if (r.onDelete) s += ` ON DELETE ${r.onDelete}`;
  if (r.onUpdate) s += ` ON UPDATE ${r.onUpdate}`;
  return s;
}

/** El valor por defecto como lo escribe Prisma.
 *
 *  Prisma no admite una expresion de SQL cualquiera, y ademas el literal TIENE
 *  QUE CUADRAR con el tipo que Prisma le da a la columna: `DEFAULT 1` en un
 *  `bit` es correcto en SQL Server y `@default(1)` en un `Boolean` no compila.
 *  Asi que el literal se lee mirando el tipo de destino y no solo como esta
 *  escrito. Lo que no es un literal va por `dbgenerated`, que se lo pasa al
 *  motor tal cual: `GETDATE()` no tiene equivalente y fingir que si lo tiene
 *  daria un schema que no corre.
 *
 *  Un texto SIN comillas no se entrecomilla aqui. En SQL `DEFAULT pendiente` no
 *  guarda la palabra: el motor busca una columna con ese nombre. Entrecomillarlo
 *  arreglaria el descuido solo en Prisma, y entonces los dos exportadores
 *  contarian cosas distintas del mismo modelo. El aviso ya lo señala.
 *
 *  `NULL` no se escribe: en Prisma eso es el tipo opcional, no un valor. */
function prismaDefault(c) {
  const v = String(c.def || "").trim();
  if (!v || /^null$/i.test(v)) return "";
  const alMotor = `dbgenerated("${v.replace(/\\/g, "\\\\").replace(/"/g, '\\"')}")`;
  const comillas = /^'([^']|'')*'$/.test(v);
  const literal = comillas ? v.slice(1, -1).replace(/''/g, "'") : v;
  const tipo = prismaType(c.type);

  if (tipo === "Boolean") {
    if (/^(1|true)$/i.test(literal)) return "true";
    if (/^(0|false)$/i.test(literal)) return "false";
    return alMotor;
  }
  if (tipo === "String") return comillas ? JSON.stringify(literal) : alMotor;
  if (tipo === "Int" || tipo === "BigInt" || tipo === "Float") {
    return /^-?\d+(\.\d+)?$/.test(literal) ? literal : alMotor;
  }
  // La fecha de ahora SI tiene equivalente, pero solo la local: `now()` de
  // Prisma es la hora de la base, asi que las formas en UTC —SYSUTCDATETIME,
  // GETUTCDATE— se quedan en `dbgenerated` en vez de cambiarles el huso por el
  // camino.
  if (tipo === "DateTime" && /^(getdate\(\)|now\(\)|current_timestamp)$/i.test(v)) return "now()";
  return alMotor;
}

/** Las acciones al borrar o actualizar, como las escribe Prisma. `NO ACTION` es
 *  lo que hace el motor sin que nadie diga nada, asi que no se escribe. */
const DZ_PRISMA_ACCION = {
  "CASCADE": "Cascade", "SET NULL": "SetNull",
  "SET DEFAULT": "SetDefault", "RESTRICT": "Restrict",
};
function prismaAccion(sql) {
  return DZ_PRISMA_ACCION[String(sql || "").trim().toUpperCase()] || "";
}
function prismaAccionASql(pr) {
  const n = String(pr || "").trim().toLowerCase();
  for (const [sql, p] of Object.entries(DZ_PRISMA_ACCION)) if (p.toLowerCase() === n) return sql;
  return "";
}

function prismaType(sqlType) {
  const s = (sqlType || "").toLowerCase();
  if (/bigint/.test(s)) return "BigInt";
  if (/int|serial/.test(s)) return "Int";
  if (/real|floa|doub|decimal|numeric|money/.test(s)) return "Float";
  if (/bool|^bit$/.test(s)) return "Boolean";
  if (/date|time/.test(s)) return "DateTime";
  if (/bytea|binary|blob|image/.test(s)) return "Bytes";
  return "String";
}
function pascal(s) {
  return String(s).replace(/(^|[_\s]+)([a-zA-Z])/g, (_, __, c) => c.toUpperCase()).replace(/[^A-Za-z0-9]/g, "") || "Modelo";
}

function designToPrisma() {
  const relFrom = {};
  const relTo = {};
  for (const r of design.relations) {
    (relFrom[r.fromTable] = relFrom[r.fromTable] || []).push(r);
    (relTo[r.toTable] = relTo[r.toTable] || []).push(r);
  }
  let out = "// Modelo generado por el diseñador de Schemir\n\n";
  for (const tbl of design.tables) {
    // En Prisma la documentacion es `///`, con tres barras: `//` es un
    // comentario del archivo y `///` viaja al cliente generado, que es donde el
    // que escribe la consulta lo tiene delante.
    for (const l of String(tbl.note || "").trim().split("\n")) {
      if (l.trim()) out += `/// ${l.trim()}\n`;
    }
    out += `model ${pascal(tbl.name)} {\n`;
    const pkCols = tbl.columns.filter((c) => c.pk).map((c) => c.name);
    for (const c of tbl.columns) {
      const nota = unaLinea(c.note);
      if (nota) out += `  /// ${nota}\n`;
      const optional = c.nn || c.pk ? "" : "?";
      let line = `  ${c.name} ${prismaType(c.type)}${optional}`;
      // El tipo del motor, cuando Prisma sabe escribirlo. Sin esto `varchar(200)`
      // sale como un `String` a secas y al volver no hay forma de recuperar ni
      // el tipo ni la longitud: `prismaType` es de muchos a uno.
      const nativo = prismaNativoDe(c);
      if (nativo && !esCalc(c.auto)) line += ` ${nativo}`;
      if (c.pk && pkCols.length === 1) line += " @id";
      if (esCalc(c.auto)) {
        // Prisma no tiene columnas calculadas: las lee de la base pero no sabe
        // declararlas. Se comenta en vez de perderse, igual que se hace con las
        // comprobaciones: quien lea el esquema ve que ahi hay algo que Prisma
        // no gestiona, y eso vale mas que una columna normal que miente.
        // Se dice SI va almacenada: es la diferencia que importa al volver, y
        // la que no todos los motores admiten.
        const comoSe = c.auto === "calcStored" ? "calculada almacenada" : "calculada";
        line += ` /// ${comoSe}: ${String(c.calc || "").trim()}`;
      } else if (c.auto === "identity") line += " @default(autoincrement())";
      else if (c.auto === "uuid") line += " @default(uuid())";
      else {
        const porDefecto = prismaDefault(c);
        if (porDefecto) line += ` @default(${porDefecto})`;
      }
      out += line + "\n";
    }
    for (const r of relFrom[tbl.id] || []) {
      const tt = dzTableById(r.toTable);
      if (!tt) continue;
      // `onDelete`/`onUpdate` y el nombre SI existen en Prisma. Y los verbos de
      // la relacion no, asi que van en un comentario en vez de perderse: son la
      // parte del modelo que se lee en voz alta.
      const partes = [];
      if (r.name) partes.push(JSON.stringify(r.name));
      partes.push(`fields: [${r.cols.map((p) => p.from).join(", ")}]`);
      partes.push(`references: [${r.cols.map((p) => p.to).join(", ")}]`);
      if (prismaAccion(r.onDelete)) partes.push(`onDelete: ${prismaAccion(r.onDelete)}`);
      if (prismaAccion(r.onUpdate)) partes.push(`onUpdate: ${prismaAccion(r.onUpdate)}`);
      if (r.verb || r.verbInv) out += `  /// verbo: ${r.verb || ""} | inverso: ${r.verbInv || ""}\n`;
      out += `  ${(tt.name || "rel").toLowerCase()} ${pascal(tt.name)} @relation(${partes.join(", ")})\n`;
    }
    for (const r of relTo[tbl.id] || []) {
      const ft = dzTableById(r.fromTable);
      if (ft) out += `  ${(ft.name || "rel").toLowerCase()}s ${pascal(ft.name)}[]\n`;
    }
    if (pkCols.length > 1) out += `  @@id([${pkCols.join(", ")}])\n`;
    // Prisma pide que el modelo empiece en mayuscula, asi que `cliente` se
    // escribe `Cliente`. `@@map` guarda el nombre de verdad —es para lo que
    // existe— y sin el, traer el archivo de vuelta renombraria la tabla.
    if (pascal(tbl.name) !== tbl.name) out += `  @@map("${tbl.name}")\n`;
    // Prisma no modela las comprobaciones. Se escriben como comentario para que
    // no desaparezcan en silencio: quien lea el schema sabe que la regla existe
    // y que tiene que ponerla el, en vez de descubrirlo con los datos ya malos.
    for (const k of tblChecks(tbl)) {
      const expr = String(k.expr || "").trim();
      // Con su nombre: lo escribio alguien a mano y perderlo al volver seria
      // devolverle una restriccion bautizada por el motor.
      if (expr) out += `  // CHECK ${k.name ? k.name + " " : ""}(${expr})\n`;
    }
    // Y las heredadas del dominio: no desaparecer en silencio vale igual para
    // estas, y mas, porque aqui ni siquiera se ven escritas en la tabla.
    for (const k of dzDomChecks(tbl)) {
      if (k.expr.trim()) out += `  // CHECK (${k.expr})  // ${k.domain}\n`;
    }
    for (const ix of tblIndexes(tbl)) {
      if (!ix.cols.length) continue;
      out += `  ${ix.unique ? "@@unique" : "@@index"}([${ix.cols.join(", ")}])\n`;
    }
    // El esquema, cuando el motor los tiene y la tabla no está en el de siempre.
    const s = tblSchema(tbl);
    if (dz?.supports_schemas && s && s !== dz.default_schema) out += `  @@schema("${s}")\n`;
    out += `}\n\n`;
  }
  return out;
}

// ── Traer un esquema de Prisma ──────────────────────────────────────────────
//
// El reverso de `designToPrisma`. Lo dificil no es leer el archivo —la gramatica
// de Prisma es pequena y regular, un bloque por modelo y un campo por linea—,
// sino que Prisma guarda MENOS que el modelo: `prismaType` es de muchos a uno,
// asi que un `Float` no dice si era `decimal(18,2)` o un `double`, y un `String`
// no trae longitud. Eso no se arregla leyendo mejor: no esta en el archivo.
//
// De ahi las dos reglas de aqui:
//
//  1. Lo que el archivo SI diga, se respeta. Los tipos nativos (`@db.VarChar(200)`)
//     mandan sobre cualquier valor por omision, y son lo que escribe tanto
//     `prisma db pull` como nuestro propio exportador.
//  2. Lo que el archivo NO diga, se supone y SE DICE. Cada suposicion y cada
//     cosa que no se pudo traer sale en el resumen del final. Es la misma regla
//     que sigue el generador de script: lo que no se puede expresar se dice,
//     nunca se cambia a la callada.

/** El motor que declara el `datasource`, para saber contra que catalogo
 *  resolver los tipos. Sin esto, un esquema de PostgreSQL leido con SQL Server
 *  puesto marcaria como desconocido cada tipo que es perfectamente valido. */
function prismaProveedor(txt) {
  const m = /datasource\s+\w+\s*\{[^}]*?provider\s*=\s*"([^"]+)"/s.exec(String(txt || ""));
  if (!m) return "";
  const p = m[1].toLowerCase();
  if (p === "postgresql" || p === "postgres") return "postgres";
  if (p === "mysql") return "mysql";
  if (p === "sqlserver") return "sqlserver";
  if (p === "sqlite") return "sqlite";
  // cockroachdb, mongodb: no son ninguno de los cuatro. Se deja el que haya.
  return "";
}

/** Nombres de tipo del motor que Prisma escribe como `@db.X`, en los dos
 *  sentidos. Es una tabla explicita y no un «pon la primera en mayuscula»
 *  porque Prisma escribe `VarChar` y no `Varchar`: inventarlo generaria un
 *  esquema que no compila, que es peor que no poner el atributo. */
const DZ_PRISMA_NATIVO = {
  varchar: "VarChar", nvarchar: "NVarChar", char: "Char", nchar: "NChar",
  text: "Text", ntext: "NText", tinytext: "TinyText", mediumtext: "MediumText", longtext: "LongText",
  decimal: "Decimal", numeric: "Decimal", money: "Money", smallmoney: "SmallMoney",
  float: "Float", real: "Real", "double precision": "DoublePrecision", double: "Double",
  int: "Int", integer: "Int", bigint: "BigInt", smallint: "SmallInt", tinyint: "TinyInt",
  bit: "Bit", boolean: "Boolean", bool: "Boolean",
  date: "Date", datetime: "DateTime", datetime2: "DateTime2", smalldatetime: "SmallDateTime",
  time: "Time", timestamp: "Timestamp", timestamptz: "Timestamptz",
  datetimeoffset: "DateTimeOffset", timetz: "Timetz",
  uniqueidentifier: "UniqueIdentifier", uuid: "Uuid",
  varbinary: "VarBinary", binary: "Binary", bytea: "ByteA", blob: "Blob", image: "Image",
  json: "Json", jsonb: "JsonB", xml: "Xml",
};
/** La vuelta: `VarChar` -> ["varchar"]. Es una LISTA porque un mismo nombre de
 *  Prisma lo escriben distinto segun el motor —`Int` es `int` en SQL Server y
 *  `integer` en PostgreSQL— y quedarse con el primero daba un aviso de tipo
 *  desconocido por un tipo que existe. En orden de preferencia. */
const DZ_PRISMA_NATIVO_INV = (() => {
  const m = {};
  for (const [sql, pr] of Object.entries(DZ_PRISMA_NATIVO)) {
    (m[pr.toLowerCase()] = m[pr.toLowerCase()] || []).push(sql);
  }
  return m;
})();

/** El `@db.X(...)` que le toca a una columna del modelo, o cadena vacia.
 *
 *  Solo para los tipos cuya grafia en Prisma se conoce con certeza. Un atributo
 *  inventado no se queda en un detalle feo: rompe el esquema entero. Y en
 *  SQLite nunca: su conector no admite tipos nativos. */
function prismaNativoDe(col) {
  if (!dz || design.dialect === "sqlite") return "";
  const nombre = DZ_PRISMA_NATIVO[String(col.type || "").toLowerCase()];
  if (!nombre) return "";
  const args = [col.a, col.b].filter((x) => String(x ?? "").trim() !== "");
  return args.length ? `@db.${nombre}(${args.join(", ")})` : `@db.${nombre}`;
}

/** El tipo del modelo que le toca a un campo de Prisma.
 *
 *  El nativo manda. Sin el hay que elegir, y se elige preguntandole al catalogo
 *  del motor en vez de a una tabla escrita aqui: la lista es de candidatos en
 *  orden de preferencia y gana el primero que el motor tenga. Asi los cuatro
 *  motores salen bien sin cuatro tablas que mantener. */
const DZ_PRISMA_ESCALAR = {
  Int: ["int", "integer"],
  BigInt: ["bigint", "integer"],
  Float: ["float", "double precision", "real", "double"],
  Decimal: ["decimal", "numeric"],
  Boolean: ["boolean", "bit", "tinyint"],
  String: ["nvarchar", "varchar", "text"],
  DateTime: ["datetime2", "timestamp", "datetime", "text"],
  Bytes: ["varbinary", "bytea", "blob"],
  Json: ["jsonb", "json", "nvarchar", "text"],
};

function prismaTipoASql(tipo, nativo, avisos, donde) {
  // Los tipos supuestos no se cuentan de uno en uno: en SQLite, donde Prisma no
  // admite tipos nativos, saldria un aviso por columna y la lista entera se
  // volveria ilegible. Se juntan por causa y se rinden al final.
  // 1) El nativo, si viene: es lo unico exacto que trae el archivo.
  if (nativo) {
    // El digito de `DateTime2` cuenta: sin el, el tipo vuelve como `datetime`.
    const m = /^([A-Za-z][A-Za-z0-9]*)\s*(?:\(\s*([^)]*)\s*\))?$/.exec(nativo.trim());
    if (m) {
      const partes = m[2] ? m[2].split(",").map((x) => x.trim()) : [];
      for (const sql of DZ_PRISMA_NATIVO_INV[m[1].toLowerCase()] || [m[1].toLowerCase()]) {
        const hallado = dzFind(sql);
        if (hallado) return conArgs(hallado, partes[0], partes[1], true);
      }
      avisa(avisos, "dz.piNativeUnknown", donde, { t: nativo });
    }
  }
  // 2) Sin nativo: el primero de los candidatos que el motor tenga.
  for (const cand of DZ_PRISMA_ESCALAR[tipo] || []) {
    const hallado = dzFind(cand);
    if (hallado) {
      const puesto = conArgs(hallado);
      // Se avisa cuando se ha INVENTADO UN NUMERO, no por cada columna.
      // `Int` -> `integer` no pierde nada: el motor tiene un entero y es ese.
      // `String` -> `varchar(255)` si: la longitud no estaba en el archivo y
      // 255 me la he sacado yo. Avisar de los dos por igual convertia el
      // resumen en ciento treinta lineas que no decian nada, y entonces
      // tampoco se leian las que si.
      if (!nativo && puesto.a !== "") avisa(avisos, "dz.piGuessType", donde, { p: tipo, s: hallado.name });
      return puesto;
    }
  }
  // 3) Ni eso: lo que haya de texto, para no dejar la columna sin tipo.
  const ult = dzFind("nvarchar") || dzFind("varchar") || dzFind("text") || (dz && dz.types[0]);
  avisa(avisos, "dz.piUnknownType", donde, { p: tipo });
  return ult ? conArgs(ult) : { type: tipo, a: "", b: "" };
}

/** Los argumentos de un tipo, sacados del catalogo del motor y no inventados:
 *  cada motor tiene su maximo y su valor habitual, y eso es un hecho del motor. */
function conArgs(ty, a, b, explicito) {
  const k = ty.args ? ty.args.kind : "plain";
  if (k === "plain") return { type: ty.name, a: "", b: "" };
  // Un `@db.DateTime2` a secas es una declaracion SIN precision, y eso es una
  // declaracion distinta de `datetime2(7)`. Rellenarla con el valor de serie
  // del motor seria inventarse algo que el archivo decia justamente al callar.
  // Solo se rellena cuando el motor exige el argumento.
  if (explicito && (a === undefined || a === "") && ty.args && ty.args.optional) {
    return { type: ty.name, a: "", b: "" };
  }
  if (k === "length") {
    const tope = ty.args.max || 0;
    let n = a !== undefined && a !== "" ? String(a) : String(Math.min(255, tope || 255));
    if (/^max$/i.test(n)) n = "max";
    else if (tope && Number(n) > tope) n = String(tope);
    return { type: ty.name, a: n, b: "" };
  }
  if (k === "precision") return { type: ty.name, a: a !== undefined && a !== "" ? String(a) : String(ty.args.default ?? ""), b: "" };
  if (k === "precision_scale") {
    return {
      type: ty.name,
      a: a !== undefined && a !== "" ? String(a) : String(ty.args.precision ?? 18),
      b: b !== undefined && b !== "" ? String(b) : String(ty.args.scale ?? 0),
    };
  }
  return { type: ty.name, a: "", b: "" };
}

/** El valor por defecto del modelo que le toca a un `@default(...)` de Prisma. */
function prismaDefaultASql(crudo) {
  const v = String(crudo || "").trim();
  if (!v) return "";
  let m = /^dbgenerated\(\s*"([\s\S]*)"\s*\)$/.exec(v);
  // `dbgenerated` es la escotilla de Prisma: dentro va SQL del motor, tal cual.
  if (m) return m[1];
  // Cada motor escribe «ahora» a su manera y eso lo dice el catalogo, no
  // esta pantalla. Sin esto, un `GETDATE()` volvia como `CURRENT_TIMESTAMP`:
  // es lo mismo, pero no es lo que habia escrito.
  if (/^now\(\)$/i.test(v)) return dz?.now_default || "CURRENT_TIMESTAMP";
  if (/^(true|false)$/i.test(v)) {
    // Un `bit` de SQL Server no entiende `TRUE`.
    const esBit = design.dialect === "sqlserver";
    return esBit ? (/^true$/i.test(v) ? "1" : "0") : v.toLowerCase();
  }
  m = /^"([\s\S]*)"$/.exec(v);
  if (m) return "'" + m[1].replace(/'/g, "''") + "'";
  if (/^-?\d+(\.\d+)?$/.test(v)) return v;
  // `auto()`, `cuid()`, `autoincrement()`, `uuid()` los trata quien llama.
  return "";
}

/** Los avisos del importador, agrupados por causa.
 *
 *  Importar un esquema de verdad —ochenta tablas— daba cuarenta lineas, y
 *  veintitantas eran el MISMO aviso cambiando el nombre de la columna. Una
 *  lista asi no se lee: se cierra. Se junta por causa, se cuenta, y se nombran
 *  unos pocos para saber donde mirar. */
function nuevosAvisos() {
  return { grupos: new Map(), sueltos: [] };
}

/** Un aviso agrupable: `clave` es la causa, `donde` el sitio, `extra` lo que
 *  cambia dentro de la frase (el tipo, el enum…). Dos avisos se juntan cuando
 *  coinciden la causa Y el `extra`: «solo dice Int» y «solo dice String» son
 *  dos cosas distintas aunque compartan plantilla. */
function avisa(av, clave, donde, extra) {
  const k = clave + "\u0001" + JSON.stringify(extra || {});
  if (!av.grupos.has(k)) av.grupos.set(k, { clave, extra: extra || {}, donde: [] });
  av.grupos.get(k).donde.push(donde);
}

/** Los sueltos primero —cada uno dice algo distinto— y los grupos despues. */
function rindeAvisos(av) {
  const out = [...av.sueltos];
  for (const g of av.grupos.values()) {
    const nombres = g.donde.slice(0, 4).join(", ");
    const resto = g.donde.length - 4;
    // Una sola vez lleva su propia frase: «en 1 columnas» no se dice.
    let linea = t(g.donde.length === 1 ? g.clave + "1" : g.clave)
      .replace("{n}", String(g.donde.length))
      .replace("{c}", resto > 0 ? nombres + t("dz.piAndMore").replace("{m}", String(resto)) : nombres);
    for (const [k, v] of Object.entries(g.extra)) linea = linea.split("{" + k + "}").join(v);
    out.push(linea);
  }
  return out;
}

/** Parte la lista de un atributo de bloque: `[a, b]` -> ["a","b"]. */
function prismaLista(s) {
  const m = /\[([^\]]*)\]/.exec(String(s || ""));
  if (!m) return [];
  return m[1].split(",").map((x) => x.trim().replace(/\(.*$/, "")).filter(Boolean);
}

/** Lee un esquema de Prisma y lo devuelve como modelo del disenador.
 *
 *  Devuelve `{ d, avisos }`: el modelo y la lista de lo que se supuso o no se
 *  pudo traer. La lista no es un adorno; es la mitad util del importador. */
function prismaAModelo(txt) {
  const avisos = nuevosAvisos();
  const lineas = String(txt || "").split(/\r?\n/);

  // ── Primera pasada: los bloques ──
  const enums = new Map();       // nombre -> [valores]
  const modelos = [];            // { nombre, doc, lineas }
  let i = 0;
  let doc = [];
  while (i < lineas.length) {
    const l = lineas[i].trim();
    let m = /^\/\/\/\s?(.*)$/.exec(l);
    if (m) { doc.push(m[1]); i++; continue; }
    if (!l || l.startsWith("//")) { i++; if (!l) doc = []; continue; }

    m = /^(model|enum|type|view)\s+([A-Za-z_][\w]*)\s*\{/.exec(l);
    if (!m) { doc = []; i++; continue; }
    const clase = m[1];
    const nombre = m[2];
    // El resto de la linea de apertura cuenta: un `enum Status { A B C }` abre y
    // cierra en la misma, y darla por abierta se tragaba el archivo entero.
    const cuerpo = [];
    const tras = l.slice(m[0].length);
    let prof = 1 + (tras.match(/\{/g) || []).length - (tras.match(/\}/g) || []).length;
    if (prof > 0) {
      if (tras.trim()) cuerpo.push(tras);
      i++;
      while (i < lineas.length && prof > 0) {
        const c = lineas[i];
        prof += (c.match(/\{/g) || []).length - (c.match(/\}/g) || []).length;
        // La linea que cierra puede traer algo delante —`@@map("users") }`— y
        // descartarla entera perdia ese atributo. `prisma format` pone la llave
        // sola, pero un archivo escrito a mano no tiene por que.
        if (prof > 0) cuerpo.push(c);
        else { const antes = c.replace(/\}\s*$/, ""); if (antes.trim()) cuerpo.push(antes); }
        i++;
      }
    } else {
      cuerpo.push(tras.replace(/\}\s*$/, ""));
      i++;
    }
    if (clase === "enum") {
      // Por espacios y no por lineas: Prisma admite las dos formas.
      enums.set(nombre, cuerpo.join("\n").split(/\s+/)
        .map((x) => x.trim()).filter((x) => x && !x.startsWith("//") && !x.startsWith("@")));
    } else if (clase === "model" || clase === "view") {
      modelos.push({ nombre, doc: doc.join("\n"), lineas: cuerpo });
      if (clase === "view") avisa(avisos, "dz.piView", nombre);
    } else {
      avisa(avisos, "dz.piTypeBlock", nombre);
    }
    doc = [];
  }

  if (!modelos.length) throw new Error(t("dz.piNoModels"));

  // ── Segunda pasada: tablas y columnas ──
  const d = {
    tables: [], relations: [], schemas: [], domains: [], areas: [], area: "",
    naming: null, seq: 1, dialect: design.dialect, version: design.version, view: design.view,
  };
  const porModelo = new Map();   // nombre del modelo -> tabla
  const nombres = new Set(modelos.map((x) => x.nombre));
  const pendientes = [];         // relaciones, cuando ya existan las dos tablas
  // Un `@map` separa el nombre del campo en Prisma del de la columna en la
  // base, y TODO lo demas del archivo —las foraneas, los indices, la primaria
  // compuesta— se escribe con el del campo. Sin traducirlo, la clave foranea
  // apunta a una columna que no existe y el indice se queda a medias.
  const mapas = new Map();       // modelo -> (campo de Prisma -> columna)
  const listas = [];             // campos de lista, para las muchos-a-muchos

  for (const mo of modelos) {
    const tbl = {
      id: "t" + d.seq++, name: mo.nombre, logical: "", schema: "", color: "",
      note: mo.doc || "", x: 0, y: 0, w: 0, h: 0, columns: [], indexes: [], checks: [],
    };
    const pkBloque = [];
    const idxBloque = [];        // se traducen al final, con el mapa ya hecho
    const mapa = new Map();
    let docCampo = [];
    let verbos = null;

    for (const bruta of mo.lineas) {
      const l = bruta.trim();
      if (!l) { docCampo = []; continue; }

      // Antes que el `///` generico, que si no se la traga: los verbos de la
      // relacion, escritos por nuestro propio exportador porque Prisma no los
      // tiene y son la parte del modelo que se lee en voz alta.
      let m = /^\/\/\/\s*verbo:\s*([^|]*)\|\s*inverso:\s*(.*)$/.exec(l);
      if (m) { verbos = { verb: m[1].trim(), verbInv: m[2].trim() }; continue; }

      m = /^\/\/\/\s?(.*)$/.exec(l);
      if (m) { docCampo.push(m[1]); continue; }

      // Nuestro propio exportador escribe las CHECK asi, porque Prisma no las
      // tiene. Leerlas de vuelta es lo que hace que exportar e importar
      // devuelva lo que tenias.
      m = /^\/\/\s*CHECK\s+(?:([A-Za-z_][\w]*)\s+)?\(([\s\S]+)\)\s*(?:\/\/\s*(.*))?$/.exec(l);
      if (m) { tbl.checks.push({ name: m[1] || "", expr: m[2].trim() }); continue; }
      if (l.startsWith("//")) continue;

      // Atributos de bloque.
      if (l.startsWith("@@")) {
        if (/^@@id\b/.test(l)) pkBloque.push(...prismaLista(l));
        else if (/^@@unique\b/.test(l)) idxBloque.push({ name: "", unique: true, cols: prismaLista(l) });
        else if (/^@@index\b/.test(l)) idxBloque.push({ name: "", unique: false, cols: prismaLista(l) });
        else if (/^@@map\b/.test(l)) { const q = /"([^"]*)"/.exec(l); if (q) tbl.name = q[1]; }
        else if (/^@@schema\b/.test(l)) { const q = /"([^"]*)"/.exec(l); if (q) tbl.schema = q[1]; }
        else if (/^@@ignore\b/.test(l)) avisa(avisos, "dz.piIgnored", mo.nombre);
        docCampo = [];
        continue;
      }

      // Un campo: nombre, tipo y atributos.
      m = /^([A-Za-z_][\w]*)\s+([A-Za-z_][\w]*)(\[\])?(\?)?\s*(.*)$/.exec(l);
      if (!m) { docCampo = []; continue; }
      const [, campo, tipo, lista, opc, resto] = m;
      const notaCampo = docCampo.join(" ").trim();
      docCampo = [];

      // ¿Apunta a otro modelo? Entonces no es columna, es relacion.
      if (nombres.has(tipo)) {
        const rel = /@relation\s*\(([\s\S]*)\)/.exec(resto);
        const campos = rel ? prismaLista(/fields\s*:\s*(\[[^\]]*\])/.exec(rel[1])?.[1] || "") : [];
        const refs = rel ? prismaLista(/references\s*:\s*(\[[^\]]*\])/.exec(rel[1])?.[1] || "") : [];
        if (campos.length && refs.length) {
          const nom = rel ? (/^\s*"([^"]*)"/.exec(rel[1])?.[1] || "") : "";
          pendientes.push({
            hija: mo.nombre, padre: tipo, campos, refs, nombre: nom,
            onDelete: prismaAccionASql(/onDelete\s*:\s*(\w+)/.exec(rel?.[1] || "")?.[1]),
            onUpdate: prismaAccionASql(/onUpdate\s*:\s*(\w+)/.exec(rel?.[1] || "")?.[1]),
            ...(verbos || {}),
          });
        } else if (lista) {
          const nom = rel ? (/^\s*"([^"]*)"/.exec(rel[1])?.[1] || "") : "";
          listas.push({ modelo: mo.nombre, otro: tipo, campo, nombre: nom });
        }
        // El lado sin `fields` es la vuelta de la relacion y no lleva columna:
        // la clave foranea esta declarada en el otro modelo.
        verbos = null;
        continue;
      }

      // Un enum: Prisma lo tiene y ningun motor de los cuatro lo tiene igual,
      // asi que baja a texto con una comprobacion que dice lo mismo. Perderlo
      // en silencio dejaria la columna aceptando cualquier cosa.
      let esEnum = enums.has(tipo);
      const nativoM = /@db\.([A-Za-z][A-Za-z0-9]*(?:\s*\([^)]*\))?)/.exec(resto);
      const nativo = nativoM ? nativoM[1] : "";
      const ty = prismaTipoASql(esEnum ? "String" : tipo, nativo, avisos, `${mo.nombre}.${campo}`);

      const col = {
        name: campo, logical: "", domain: "", type: ty.type, a: ty.a, b: ty.b,
        auto: "", def: "", note: notaCampo, calc: "",
        pk: /@id\b/.test(resto), nn: !opc,
      };
      if (col.pk) col.nn = true;

      // El nombre real de la columna, cuando el del campo no lo es.
      const mm = /@map\s*\(\s*"([^"]*)"\s*\)/.exec(resto);
      if (mm) col.name = mm[1];
      mapa.set(campo, col.name);

      if (esEnum) {
        const vals = enums.get(tipo).map((v) => "'" + v.replace(/'/g, "''") + "'").join(", ");
        if (vals) tbl.checks.push({ name: "", expr: `${col.name} IN (${vals})` });
        avisa(avisos, "dz.piEnum", `${mo.nombre}.${campo}`, { e: tipo });
      }

      // Calculada: nuestra propia convencion al exportar.
      const calc = /\/\/\/\s*calculada(\s+almacenada)?\s*:\s*([\s\S]+)$/.exec(bruta);
      if (calc) {
        col.calc = calc[2].trim();
        // PostgreSQL solo tiene calculadas almacenadas, asi que alli no hay
        // eleccion que hacer.
        const almacenada = !!calc[1] || design.dialect === "postgres";
        col.auto = almacenada ? "calcStored" : "calc";
        if (!calc[1] && design.dialect === "postgres") {
          avisa(avisos, "dz.piCalcStored", `${mo.nombre}.${campo}`);
        }
      } else {
        const def = /@default\s*\(([\s\S]*?)\)\s*(?:@|$)/.exec(resto + " ");
        const dv = def ? def[1].trim() : "";
        if (/^autoincrement\(\)$/.test(dv)) col.auto = "identity";
        else if (/^(uuid|cuid)\(\)$/.test(dv)) col.auto = "uuid";
        else col.def = prismaDefaultASql(dv);
      }
      if (/@updatedAt\b/.test(resto)) avisa(avisos, "dz.piUpdatedAt", `${mo.nombre}.${campo}`);
      if (/@unique\b/.test(resto)) tbl.indexes.push({ name: "", unique: true, cols: [col.name] });

      tbl.columns.push(col);
    }

    const comoColumna = (n) => mapa.get(n) || n;
    for (const n of pkBloque) {
      const c = tbl.columns.find((x) => x.name === comoColumna(n));
      if (c) { c.pk = true; c.nn = true; }
    }
    for (const ix of idxBloque) {
      tbl.indexes.push({ ...ix, cols: ix.cols.map(comoColumna) });
    }
    d.tables.push(tbl);
    porModelo.set(mo.nombre, tbl);
    mapas.set(mo.nombre, mapa);
  }

  // ── Relaciones ──
  for (const p of pendientes) {
    const hija = porModelo.get(p.hija);
    const padre = porModelo.get(p.padre);
    if (!hija || !padre) continue;
    // Cada lado se traduce con SU mapa: `fields` son campos de la hija y
    // `references` campos del padre.
    const mh = mapas.get(p.hija) || new Map();
    const mp = mapas.get(p.padre) || new Map();
    d.relations.push({
      id: "r" + d.seq++, name: p.nombre, fromTable: hija.id, toTable: padre.id,
      cols: p.campos.map((x, k) => ({
        from: mh.get(x) || x,
        to: mp.get(p.refs[k]) || p.refs[k] || mh.get(x) || x,
      })),
      onDelete: p.onDelete || "", onUpdate: p.onUpdate || "",
      verb: p.verb || "", verbInv: p.verbInv || "",
    });
  }

  // ── Muchos a muchos implicitas ──
  //
  // Prisma no escribe la tabla intermedia: se la inventa por dentro. Traerla
  // como una tabla de verdad es lo unico que deja un modelo que se pueda
  // exportar a SQL; dejarla fuera perderia la relacion entera sin decirlo.
  const hechas = new Set();
  for (const a of listas) {
    // Tres condiciones, y las tres hacen falta:
    //
    //  - `b !== a`: un arbol —`children Menu[]` con `parent Menu?`— tiene UNA
    //    sola lista, que se encontraba a si misma y se convertia en una tabla
    //    intermedia `menu_menu` que nadie habia pedido.
    //  - el mismo nombre de relacion: dos listas entre los mismos dos modelos
    //    pero de relaciones DISTINTAS no son una muchos-a-muchos.
    //  - que no haya ya una foranea con ese nombre: entonces la lista es la
    //    vuelta de esa foranea, no la mitad de una muchos-a-muchos.
    const vuelta = listas.find((b) => b !== a && b.modelo === a.otro && b.otro === a.modelo && b.nombre === a.nombre);
    if (!vuelta) continue;
    if (pendientes.some((p) => p.nombre === a.nombre &&
        ((p.hija === a.modelo && p.padre === a.otro) || (p.hija === a.otro && p.padre === a.modelo)))) continue;
    const clave = [a.modelo, a.otro].sort().join("\u0001");
    if (hechas.has(clave)) continue;
    hechas.add(clave);
    const ta = porModelo.get(a.modelo);
    const tb = porModelo.get(a.otro);
    if (!ta || !tb) continue;
    const pkDe = (tt) => tt.columns.find((c) => c.pk) || tt.columns[0];
    const ka = pkDe(ta);
    const kb = pkDe(tb);
    if (!ka || !kb) continue;
    const puente = {
      id: "t" + d.seq++, name: `${ta.name}_${tb.name}`, logical: "", schema: ta.schema,
      color: "", note: "", x: 0, y: 0, w: 0, h: 0,
      columns: [
        { name: `${ta.name.toLowerCase()}_${ka.name}`, logical: "", domain: "", type: ka.type, a: ka.a, b: ka.b, auto: "", def: "", note: "", calc: "", pk: true, nn: true },
        { name: `${tb.name.toLowerCase()}_${kb.name}`, logical: "", domain: "", type: kb.type, a: kb.a, b: kb.b, auto: "", def: "", note: "", calc: "", pk: true, nn: true },
      ],
      indexes: [], checks: [],
    };
    d.tables.push(puente);
    d.relations.push({ id: "r" + d.seq++, name: "", fromTable: puente.id, toTable: ta.id,
      cols: [{ from: puente.columns[0].name, to: ka.name }], onDelete: "", onUpdate: "", verb: "", verbInv: "" });
    d.relations.push({ id: "r" + d.seq++, name: "", fromTable: puente.id, toTable: tb.id,
      cols: [{ from: puente.columns[1].name, to: kb.name }], onDelete: "", onUpdate: "", verb: "", verbInv: "" });
    avisos.sueltos.push(t("dz.piManyToMany").replace("{a}", ta.name).replace("{b}", tb.name).replace("{t}", puente.name));
  }

  // Sin `@@schema`, la tabla esta en el de siempre. Se escribe en vez de
  // dejarlo vacio para que coincida con lo que devuelve leer una base, donde el
  // esquema siempre viene puesto.
  if (dz && dz.supports_schemas) {
    for (const tt of d.tables) if (!tt.schema) tt.schema = dz.default_schema || "";
  }

  // Los esquemas que aparecieron, para que el arbol del modelo los liste.
  for (const tt of d.tables) {
    if (tt.schema && !d.schemas.includes(tt.schema)) d.schemas.push(tt.schema);
  }
  return { d: migrateDesign(d), avisos: rindeAvisos(avisos) };
}

// ── El diagrama como imagen ─────────────────────────────────────────────────

/** Escapa un texto para que quepa dentro de un SVG. */
function svgEsc(v) {
  return String(v ?? "")
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

/** Un color calculado, o `nada` si es transparente. */
function svgColor(v, nada) {
  const c = String(v || "").trim();
  if (!c || c === "transparent" || /rgba\([^)]*,\s*0\s*\)$/.test(c)) return nada;
  return c;
}

/** El diagrama de ahora mismo, como un SVG que se abre en cualquier parte.
 *
 *  Se MIDE el lienzo en vez de volver a calcular donde va cada cosa. El
 *  diseñador ya coloco las tarjetas, las filas y las lineas, y re-deducirlo
 *  aqui seria escribir por segunda vez una maquetacion que ya existe: se
 *  separarian al primer cambio en el CSS, y la imagen dejaria de parecerse a
 *  lo que tienes delante. Asi que se leen las posiciones con `offset*` —que el
 *  zoom no toca— y los colores y tipografias con `getComputedStyle`.
 *
 *  Sale lo que SE VE: el recorte del area que estes mirando, el nivel de
 *  detalle que tengas puesto y el tema claro u oscuro. Es mas predecible que
 *  adivinar lo que querias. */
function dzDiagramaSvg() {
  const zona = document.getElementById("dz-scale");
  if (!zona) return "";
  const tarjetas = [...zona.querySelectorAll(".dz-table")];
  if (!tarjetas.length) return "";

  // El recuadro justo de lo que hay, con un margen para que no quede pegado.
  const AIRE = 24;
  const x0 = Math.min(...tarjetas.map((c) => c.offsetLeft)) - AIRE;
  const y0 = Math.min(...tarjetas.map((c) => c.offsetTop)) - AIRE;
  const x1 = Math.max(...tarjetas.map((c) => c.offsetLeft + c.offsetWidth)) + AIRE;
  const y1 = Math.max(...tarjetas.map((c) => c.offsetTop + c.offsetHeight)) + AIRE;
  const ancho = Math.ceil(x1 - x0);
  const alto = Math.ceil(y1 - y0);

  const est = getComputedStyle(document.body);
  const fondo = svgColor(est.backgroundColor, "#ffffff");
  const partes = [];
  partes.push(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${ancho}" height="${alto}"` +
      ` viewBox="0 0 ${ancho} ${alto}" font-family="${svgEsc(est.fontFamily)}">`
  );
  partes.push(
    '<defs>' +
      '<marker id="crow" viewBox="0 0 12 12" refX="0" refY="6" markerWidth="12" markerHeight="12"' +
      ' markerUnits="userSpaceOnUse" orient="auto"><path d="M0 1 L10 6 M0 6 L10 6 M0 11 L10 6"' +
      ' fill="none" stroke="currentColor" stroke-width="1.5"/></marker>' +
      '<marker id="one" viewBox="0 0 12 12" refX="11" refY="6" markerWidth="12" markerHeight="12"' +
      ' markerUnits="userSpaceOnUse" orient="auto"><path d="M8 1 L8 11"' +
      ' fill="none" stroke="currentColor" stroke-width="1.5"/></marker>' +
    '</defs>'
  );
  partes.push(`<rect width="${ancho}" height="${alto}" fill="${fondo}"/>`);

  // Las lineas van DEBAJO de las tarjetas, como en el lienzo.
  const lineas = [...zona.querySelectorAll("#dz-edges polyline")];
  for (const l of lineas) {
    const e = getComputedStyle(l);
    const trazo = svgColor(e.stroke, "#888888");
    const pts = (l.getAttribute("points") || "")
      .trim().split(/\s+/)
      .map((p) => { const [a, b] = p.split(","); return `${(+a - x0).toFixed(1)},${(+b - y0).toFixed(1)}`; })
      .join(" ");
    const guion = e.strokeDasharray && e.strokeDasharray !== "none"
      ? ` stroke-dasharray="${svgEsc(e.strokeDasharray)}"` : "";
    partes.push(
      `<polyline points="${pts}" fill="none" stroke="${trazo}" color="${trazo}"` +
        ` stroke-width="${e.strokeWidth || 1.5}"${guion} marker-start="url(#crow)" marker-end="url(#one)"/>`
    );
  }
  // Las frases verbales, que en logico cuelgan de la linea.
  for (const tx of zona.querySelectorAll("#dz-edges text")) {
    const e = getComputedStyle(tx);
    partes.push(
      `<text x="${(+tx.getAttribute("x") - x0).toFixed(1)}" y="${(+tx.getAttribute("y") - y0).toFixed(1)}"` +
        ` font-size="${e.fontSize}" fill="${svgColor(e.fill, "#888")}"` +
        ` text-anchor="${tx.getAttribute("text-anchor") || "start"}">${svgEsc(tx.textContent)}</text>`
    );
  }

  tarjetas.forEach((card, idx) => {
    const cx = card.offsetLeft - x0;
    const cy = card.offsetTop - y0;
    const cw = card.offsetWidth;
    const ch = card.offsetHeight;
    const ec = getComputedStyle(card);
    const radio = parseFloat(ec.borderTopLeftRadius) || 8;
    // Cada tarjeta en su grupo y con su recorte: un nombre largo se corta en
    // el borde igual que en pantalla, en vez de salirse por encima de la de
    // al lado.
    // Por indice y no por posicion: dos tarjetas superpuestas caerian en el
    // mismo id, y la segunda se recortaria con la caja de la primera.
    const clip = "c" + idx;
    partes.push(`<g><clipPath id="${clip}"><rect x="${cx}" y="${cy}" width="${cw}" height="${ch}" rx="${radio}"/></clipPath>`);
    partes.push(
      `<rect x="${cx}" y="${cy}" width="${cw}" height="${ch}" rx="${radio}"` +
        ` fill="${svgColor(ec.backgroundColor, "#fff")}" stroke="${svgColor(ec.borderTopColor, "#ccc")}"` +
        ` stroke-width="${parseFloat(ec.borderTopWidth) || 1}"/>`
    );
    partes.push(`<g clip-path="url(#${clip})">`);

    // La cabecera lleva su propio fondo y su raya de abajo.
    const head = card.querySelector(".dz-head");
    if (head) {
      const eh = getComputedStyle(head);
      const hf = svgColor(eh.backgroundColor, null);
      if (hf) {
        partes.push(`<rect x="${cx}" y="${cy + head.offsetTop}" width="${cw}" height="${head.offsetHeight}" fill="${hf}"/>`);
      }
      const raya = svgColor(eh.borderBottomColor, null);
      if (raya && parseFloat(eh.borderBottomWidth) > 0) {
        const yy = cy + head.offsetTop + head.offsetHeight;
        partes.push(`<line x1="${cx}" y1="${yy}" x2="${cx + cw}" y2="${yy}" stroke="${raya}" stroke-width="${parseFloat(eh.borderBottomWidth)}"/>`);
      }
    }
    // Y la raya que separa la clave primaria del resto.
    for (const caja of card.querySelectorAll(".dz-cols")) {
      const e2 = getComputedStyle(caja);
      const raya = svgColor(e2.borderBottomColor, null);
      if (raya && parseFloat(e2.borderBottomWidth) > 0) {
        const yy = cy + caja.offsetTop + caja.offsetHeight;
        partes.push(`<line x1="${cx}" y1="${yy}" x2="${cx + cw}" y2="${yy}" stroke="${raya}" stroke-width="${parseFloat(e2.borderBottomWidth)}"/>`);
      }
    }

    // Los textos: se cogen las HOJAS, los elementos que no tienen dentro otro
    // con texto. Asi cada cadena se escribe una sola vez y en su sitio, sin
    // repetir la del padre encima.
    for (const el of card.querySelectorAll("*")) {
      // Los CONTROLES no son parte del diagrama. El lapiz, la equis y el asa
      // de arrastre estan ahi para manejar la tarjeta, y en una imagen que va
      // a un documento solo serian ruido: nadie puede pulsarlos.
      if (el.tagName === "BUTTON" || el.classList.contains("dz-move")) continue;
      if (el.children.length && [...el.children].some((h) => h.textContent.trim())) continue;
      const txt = el.textContent.trim();
      if (!txt) continue;
      if (el.offsetParent === null && !card.contains(el.offsetParent)) continue;
      const e3 = getComputedStyle(el);
      if (e3.display === "none" || e3.visibility === "hidden") continue;
      // La linea base, a ojo pero igual en todas: el centro de la caja mas
      // media altura de letra.
      const alturaLinea = el.offsetHeight || parseFloat(e3.fontSize) * 1.4;
      const base = cy + el.offsetTop + alturaLinea / 2 + parseFloat(e3.fontSize) * 0.35;
      const izq = cx + el.offsetLeft;
      partes.push(
        `<text x="${izq.toFixed(1)}" y="${base.toFixed(1)}" font-size="${e3.fontSize}"` +
          ` font-weight="${e3.fontWeight}" fill="${svgColor(e3.color, "#222")}">${svgEsc(txt)}</text>`
      );
    }
    partes.push("</g></g>");
  });
  partes.push("</svg>");
  return partes.join("\n");
}

/** Guarda el diagrama como SVG. */
async function dzExportarDiagrama() {
  const svg = dzDiagramaSvg();
  if (!svg) { alert(t("dz.svgEmpty")); return; }
  try {
    const nombre = (design.area || "modelo").replace(/[^\w\-]+/g, "_").toLowerCase() + ".svg";
    const path = await saveFileDialog(t("dz.svgSave"), nombre, "SVG", "svg");
    if (path) {
      await invoke("save_text_file", { path, content: svg });
      setDzStatus(t("dz.svgDone"));
    }
  } catch (e) {
    alert(t("dz.svgFail") + "\n\n" + (e?.message || e));
  }
}

/** Una celda del informe. Lo vacio lleva una raya a proposito: una celda en
 *  blanco se confunde con que el dato falta por recoger, y la raya dice que
 *  ahi no hay nada porque no lo hay. */
function infCell(v) {
  const x = String(v ?? "").trim();
  return x ? esc(x) : '<span class="nada">&mdash;</span>';
}

/** El modelo de ahora mismo como un documento que se lee.
 *
 *  Un solo archivo HTML, sin nada de fuera: el diagrama va DENTRO, como SVG,
 *  no como un enlace a una imagen al lado. Un informe que depende de un
 *  segundo archivo llega sin el diagrama en cuanto alguien lo reenvia, y
 *  llega ROTO, que es peor que llegar sin diagrama. Al ser HTML se abre en
 *  cualquier parte y se imprime a PDF desde el navegador, y el SVG de dentro
 *  no se pixela al hacerlo.
 *
 *  Sale lo que SE VE, igual que el diagrama: el area que estes mirando y la
 *  vista (logica o fisica) que tengas puesta. Esto es lo contrario de lo que
 *  hace el script, y a proposito. El SQL se genera SIEMPRE del modelo entero
 *  porque un script recortado falla al ejecutarlo —la foranea a una tabla que
 *  quedo fuera no encuentra a donde apuntar—; un informe recortado no falla,
 *  es justo lo que hace falta para documentar un subsistema. Lo que no puede
 *  pasar es que se confunda con el modelo completo: por eso, cuando hay area,
 *  lo dice la cabecera y se listan las relaciones que se van fuera. */
function dzInforme() {
  const tablas = dzVisible();
  if (!tablas.length) return "";
  const area = dzArea();
  const rels = dzVisibleRels();
  // Las etiquetas del documento, juntas aqui. El informe es lo que mas sale
  // de la aplicacion —se manda, se imprime, se archiva—, asi que se traduce
  // igual que la pantalla: uno en castellano salido de un programa en ingles
  // no lo lee a quien se le manda.
  const L = {
    col: t("inf.col"), tipo: t("inf.type"), nulos: t("inf.nulls"), def: t("inf.default"),
    clave: t("inf.key"), definicion: t("inf.def"), ix: t("inf.indexes"), ck: t("inf.checks"),
    rel: t("inf.rels"), unico: t("inf.unique"), dom: t("inf.domain"), auto: t("inf.auto"), calc: t("inf.calc"),
    apunta: t("inf.pointsTo"), recibe: t("inf.receives"), motor: t("inf.engine"),
    vista: t("inf.view"), logica: t("inf.viewLogical"), fisica: t("inf.viewPhysical"),
    tablas: t("inf.tables"), cols: t("inf.columns"), relsN: t("inf.relations"),
    ixN: t("inf.indexN"), diagrama: t("inf.diagram"), hTablas: t("inf.hTables"),
    hFuera: t("inf.hOutside"), fueraNota: t("inf.outsideNote"), hDom: t("inf.hDomains"),
    nombre: t("inf.name"), pie: t("inf.footer"), regla: t("inf.rule"),
  };
  const fuera = dzOutRels();
  const logico = dzLogical();
  const nombreTabla = (tbl) => tbl && (tblName(tbl) || tbl.name);
  const porId = (id) => design.tables.find((x) => x.id === id);

  // El nombre que NO se esta mostrando, para ponerlo al lado cuando dice algo
  // distinto. Un documento que solo trae el nombre fisico no lo lee quien pidio
  // el modelo, y uno que solo trae el logico no lo usa quien lo tiene que
  // construir.
  const otroNombre = (principal, alterno) => {
    const a = String(alterno || "").trim();
    return a && a !== principal ? `<span class="alt">${esc(a)}</span>` : "";
  };

  // La regla que la columna hereda de su dominio, debajo del tipo. En el
  // modelo no esta escrita en la columna —vive en el dominio, una sola vez—,
  // pero en un informe hay que poder leerla sin saltar a la tabla de dominios.
  const reglaDe = (col) => {
    const d = col.domain ? dzDomain(col.domain) : null;
    const expr = String(d?.check || "").trim();
    return expr ? `<div class="regla"><code>${esc(dzDomCheckFor(expr, col.name))}</code></div>` : "";
  };

  // La expresion de una columna calculada, tambien debajo del tipo: es de donde
  // sale su valor, y un informe que diga `decimal(18,2)` y nada mas haria
  // pensar que alguien la escribe.
  const calcDe = (col) =>
    esCalc(col.auto) && String(col.calc || "").trim()
      ? `<div class="regla"><code>= ${esc(String(col.calc).trim())}</code></div>`
      : "";

  const filasCol = (tbl) =>
    tbl.columns
      .map((col) => {
        const mostrado = colDisplay(col) || col.name;
        const pk = col.pk ? '<span class="tag pk">PK</span>' : "";
        // La FK se mira en el modelo ENTERO y no en el area: una columna que es
        // clave foranea lo sigue siendo aunque la tabla a la que apunta se haya
        // quedado fuera del recorte. Marcarla solo dentro del area diria que la
        // columna cambia de naturaleza segun por donde mires.
        const esFk = design.relations.some(
          (r) => r.fromTable === tbl.id && r.cols.some((p) => p.from === col.name)
        );
        const fk = esFk ? '<span class="tag fk">FK</span>' : "";
        return `<tr>
<td class="n">${esc(mostrado)}${otroNombre(mostrado, logico ? col.name : col.logical)}</td>
<td class="t"><code>${infCell(col.domain || fullType(col))}</code>${col.domain ? `<span class="tag dom">${esc(L.dom)}</span>` : ""}${reglaDe(col)}${calcDe(col)}</td>
<td class="c">${col.nullable ? infCell("") : "NOT NULL"}</td>
<td class="c"><code>${infCell(col.def)}</code></td>
<td class="c">${pk}${fk}${col.auto ? `<span class="tag">${esc(esCalc(col.auto) ? L.calc : L.auto)}</span>` : ""}</td>
<td class="d">${infCell(col.note)}</td>
</tr>`;
      })
      .join("\n");

  const bloqueTabla = (tbl) => {
    const mostrado = nombreTabla(tbl);
    // El esquema solo en la vista fisica, que es la regla que ya sigue la
    // pantalla: un esquema es una carpeta de la base de datos y no significa
    // nada en un modelo de negocio.
    const esquema = !logico && dz?.supports_schemas && tbl.schema ? `${esc(tbl.schema)}.` : "";
    const ix = (tbl.indexes || [])
      .map(
        (i) =>
          `<li><code>${esc(dzIxName(tbl, i))}</code> ${i.unique ? `<span class="tag">${esc(L.unico)}</span>` : ""} (${i.cols.map(esc).join(", ")})</li>`
      )
      .join("");
    const ck = (tbl.checks || [])
      .filter((k) => k.expr)
      .map((k) => `<li><code>${esc(k.name || "")}</code> <code>${esc(k.expr)}</code></li>`)
      .join("");
    // Las relaciones de ESTA tabla, en las dos direcciones y dichas con
    // palabras: quien lee un informe quiere saber que un pedido es DE un
    // cliente, no que `pedido.cliente_id` referencia `cliente.id`.
    const suyas = rels
      .filter((r) => r.fromTable === tbl.id || r.toTable === tbl.id)
      .map((r) => {
        const hija = porId(r.fromTable);
        const padre = porId(r.toTable);
        const yo = r.fromTable === tbl.id;
        const otro = nombreTabla(yo ? padre : hija);
        const verbo = yo ? r.verb : r.verbInv;
        const pares = r.cols.map((p) => `${esc(p.from)} &rarr; ${esc(p.to)}`).join(", ");
        const frase = verbo
          ? `${esc(verbo)} <strong>${esc(otro)}</strong>`
          : yo
            ? `${esc(L.apunta)} <strong>${esc(otro)}</strong>`
            : `${esc(L.recibe)} <strong>${esc(otro)}</strong>`;
        return `<li>${frase} <span class="pares">(${pares})</span></li>`;
      })
      .join("");
    return `<section class="tabla">
<h3>${esquema}${esc(mostrado)}${otroNombre(mostrado, logico ? tbl.name : tbl.logical)}</h3>
${tbl.note ? `<p class="def">${esc(tbl.note)}</p>` : ""}
<table class="cols">
<colgroup><col class="c-nom" /><col class="c-tipo" /><col class="c-nul" /><col class="c-def" /><col class="c-cla" /><col class="c-dfn" /></colgroup>
<thead><tr><th>${esc(L.col)}</th><th>${esc(L.tipo)}</th><th>${esc(L.nulos)}</th><th>${esc(L.def)}</th><th>${esc(L.clave)}</th><th>${esc(L.definicion)}</th></tr></thead>
<tbody>
${filasCol(tbl)}
</tbody>
</table>
${ix ? `<h4>${esc(L.ix)}</h4><ul class="lista">${ix}</ul>` : ""}
${ck ? `<h4>${esc(L.ck)}</h4><ul class="lista">${ck}</ul>` : ""}
${suyas ? `<h4>${esc(L.rel)}</h4><ul class="lista">${suyas}</ul>` : ""}
</section>`;
  };

  // Cuatro columnas y no tres. La primera version ponia `d.def` bajo el
  // titulo «Definicion», y `def` es el VALOR POR DEFECTO: el informe ensenaba
  // un `0` donde decia que iba la explicacion.
  const dominios = (design.domains || [])
    .map(
      (d) =>
        `<tr><td class="n">${esc(d.name)}</td>` +
        `<td class="t"><code>${infCell(fullType(d))}</code></td>` +
        `<td class="c"><code>${infCell(d.def)}</code></td>` +
        `<td class="t"><code>${infCell(d.check)}</code></td>` +
        `<td class="d">${infCell(d.note)}</td></tr>`
    )
    .join("");

  const salientes = fuera
    .map((r) => {
      const hija = porId(r.fromTable);
      const padre = porId(r.toTable);
      return `<li><strong>${esc(nombreTabla(hija) || "?")}</strong> &rarr; <strong>${esc(nombreTabla(padre) || "?")}</strong></li>`;
    })
    .join("");

  const svg = dzDiagramaSvg();
  const titulo = area ? area.name : t("inf.all");
  const hoy = new Date().toLocaleDateString();
  const motor = (design.dialect || "") + (design.version ? ` ${design.version}` : "");

  return `<!DOCTYPE html>
<html lang="es">
<head>
<meta charset="utf-8" />
<title>${esc(titulo)}</title>
<style>
:root { --tinta:#1a1d23; --suave:#5a6474; --linea:#d8dee8; --fondo:#fff; --caja:#f6f8fb; }
* { box-sizing: border-box; }
body { margin:0; padding:32px; background:var(--fondo); color:var(--tinta);
  font:14px/1.55 -apple-system,Segoe UI,Roboto,Helvetica,Arial,sans-serif; }
.hoja { max-width:980px; margin:0 auto; }
h1 { font-size:26px; margin:0 0 4px; font-weight:600; }
h2 { font-size:19px; margin:34px 0 12px; padding-bottom:6px; border-bottom:2px solid var(--linea); font-weight:600; }
h3 { font-size:16px; margin:0 0 6px; font-weight:600; }
h4 { font-size:12px; margin:14px 0 5px; color:var(--suave); text-transform:uppercase; letter-spacing:.6px; font-weight:600; }
.meta { color:var(--suave); font-size:13px; margin:0 0 20px; }
.meta b { color:var(--tinta); font-weight:600; }
.aviso { background:var(--caja); border-left:3px solid #b9731a; padding:10px 14px; margin:0 0 20px; font-size:13px; }
.cifras { display:flex; gap:22px; flex-wrap:wrap; margin:0 0 24px; padding:12px 16px; background:var(--caja); border-radius:6px; }
.cifras div { font-size:13px; color:var(--suave); }
.cifras b { display:block; font-size:21px; color:var(--tinta); font-weight:600; }
.diagrama { margin:0 0 8px; text-align:center; }
.diagrama svg { max-width:100%; height:auto; border:1px solid var(--linea); border-radius:6px; }
.tabla { margin:0 0 26px; padding:16px; border:1px solid var(--linea); border-radius:8px; }
.def { margin:0 0 10px; color:var(--suave); font-size:13px; font-style:italic; }
/* Anchos fijos y no automaticos. Con el ancho automatico el navegador reparte
   segun lo que mide cada celda, y como tres columnas van en una sola linea y
   dos llevan <code>, a la definicion le quedaban cien pixeles: una nota de dos
   frases caia a UNA PALABRA POR LINEA y la tabla se iba doscientas lineas
   hacia abajo. La definicion es la columna que de verdad se lee en un informe,
   asi que se le da el tercio y las demas se ajustan a lo que miden. */
table { width:100%; border-collapse:collapse; font-size:13px; table-layout:fixed; }
table.cols col.c-nom { width:18%; } table.cols col.c-tipo { width:17%; }
table.cols col.c-nul { width:9%; }  table.cols col.c-def { width:13%; }
table.cols col.c-cla { width:9%; }  table.cols col.c-dfn { width:34%; }
/* Y que una palabra larguisima parta en vez de desbordar la celda: un valor
   por defecto o un nombre generado pueden no traer ni un espacio. */
td, th { overflow-wrap:anywhere; }
th { text-align:left; font-weight:600; font-size:11px; text-transform:uppercase; letter-spacing:.5px;
  color:var(--suave); border-bottom:1px solid var(--linea); padding:5px 8px; }
td { padding:5px 8px; border-bottom:1px solid #eef1f6; vertical-align:top; }
tr:last-child td { border-bottom:none; }
td.n { font-weight:600; }
td.d { color:var(--suave); }
code { font:12px/1.4 ui-monospace,SFMono-Regular,Consolas,monospace; background:var(--caja); padding:1px 4px; border-radius:3px; }
.alt { color:var(--suave); font-weight:400; font-size:12px; margin-left:7px; }
.nada { color:#aeb6c2; }
.tag { display:inline-block; font-size:10px; font-weight:600; padding:1px 5px; border-radius:3px;
  background:var(--caja); color:var(--suave); margin-right:3px; letter-spacing:.3px; }
.tag.pk { background:#fdf0d8; color:#8a5a08; }
.tag.fk { background:#e4f0fb; color:#1a5490; }
.tag.dom { background:#ece9fb; color:#4b3f9e; margin-left:5px; }
.regla { margin-top:3px; font-size:11px; color:var(--suave); }
.lista { margin:0; padding-left:18px; font-size:13px; }
.lista li { margin:2px 0; }
.pares { color:var(--suave); font-size:12px; }
footer { margin-top:34px; padding-top:12px; border-top:1px solid var(--linea); color:var(--suave); font-size:12px; }
@media print {
  body { padding:0; }
  /* Que una tabla no se parta por la mitad entre dos hojas: lo que se imprime
     se lee tabla por tabla, y media tabla al pie de una pagina obliga a pasar
     adelante y atras para leer una sola. */
  .tabla { page-break-inside:avoid; border-color:#bbb; }
  h2 { page-break-after:avoid; }
  .cifras, .aviso { background:none; border:1px solid #bbb; }
}
</style>
</head>
<body>
<div class="hoja">
<h1>${esc(titulo)}</h1>
<p class="meta">${esc(L.motor)}: <b>${esc(motor || "—")}</b> &nbsp;·&nbsp; ${esc(L.vista)}: <b>${esc(logico ? L.logica : L.fisica)}</b> &nbsp;·&nbsp; ${esc(hoy)}</p>
${area ? `<p class="aviso">${t("inf.areaWarn").replace("{area}", esc(area.name)).replace("{n}", tablas.length).replace("{total}", design.tables.length)}</p>` : ""}
<div class="cifras">
<div><b>${tablas.length}</b>${esc(L.tablas)}</div>
<div><b>${tablas.reduce((n, x) => n + x.columns.length, 0)}</b>${esc(L.cols)}</div>
<div><b>${rels.length}</b>${esc(L.relsN)}</div>
<div><b>${tablas.reduce((n, x) => n + (x.indexes || []).length, 0)}</b>${esc(L.ixN)}</div>
</div>
${svg ? `<h2>${esc(L.diagrama)}</h2><div class="diagrama">${svg}</div>` : ""}
<h2>${esc(L.hTablas)}</h2>
${tablas.map(bloqueTabla).join("\n")}
${salientes ? `<h2>${esc(L.hFuera)}</h2>
<p class="meta">${esc(L.fueraNota)}</p>
<ul class="lista">${salientes}</ul>` : ""}
${dominios ? `<h2>${esc(L.hDom)}</h2>
<table><thead><tr><th>${esc(L.nombre)}</th><th>${esc(L.tipo)}</th><th>${esc(L.def)}</th><th>${esc(L.regla)}</th><th>${esc(L.definicion)}</th></tr></thead><tbody>${dominios}</tbody></table>` : ""}
<footer>${esc(L.pie)}</footer>
</div>
</body>
</html>
`;
}

async function dzExportarInforme() {
  const html = dzInforme();
  if (!html) { alert(t("dz.infEmpty")); return; }
  try {
    const nombre = (design.area || "modelo").replace(/[^\w\-]+/g, "_").toLowerCase() + ".html";
    const path = await saveFileDialog(t("dz.infSave"), nombre, "HTML", "html");
    if (path) {
      await invoke("save_text_file", { path, content: html });
      setDzStatus(t("dz.infDone"));
    }
  } catch (e) {
    alert(t("dz.infFail") + "\n\n" + (e?.message || e));
  }
}

function showDesignOutput(title, text) {
  lastDesignOut = text;
  document.getElementById("dz-output-title").textContent = title;
  document.getElementById("design-box").innerHTML = highlightSql(text);
  const box = document.getElementById("design-output");
  box.hidden = false;
  box.scrollIntoView({ behavior: "smooth", block: "nearest" });
}

// ── Enganches de la interfaz del diseñador ──
document.getElementById("view-logical").addEventListener("click", () => setView("logical"));
document.getElementById("view-physical").addEventListener("click", () => setView("physical"));

document.getElementById("mode-design").addEventListener("click", () => showDesigner(true));
document.getElementById("mode-compare").addEventListener("click", () => showDesigner(false));

document.getElementById("design-dialect").addEventListener("change", (e) => applyDialect(e.target.value));
document.getElementById("design-version").addEventListener("change", (e) => {
  design.version = e.target.value;
  saveDesign();
  renderDesigner();
});

function nuevaTabla() {
  const n = design.tables.length;
  const nueva = {
    id: "t" + design.seq++,
    name: "tabla_" + (n + 1),
    schema: dz?.default_schema || "",
    x: 20 + (n % 4) * 250,
    y: 20 + Math.floor(n / 4) * 230,
    columns: [newPkColumn()],
  };
  design.tables.push(nueva);
  dzJoinArea(nueva);
  saveDesign();
  renderDesigner();
}
document.getElementById("add-table").addEventListener("click", nuevaTabla);

function nuevoEsquema() { return askNewSchema().then(renderDesigner); }
document.getElementById("add-schema").addEventListener("click", nuevoEsquema);

document.getElementById("design-area").addEventListener("change", (e) => setArea(e.target.value));

/** La caja de una tabla en coordenadas del MODELO.
 *
 *  Se mide con `offsetWidth`/`offsetHeight` y no con `getBoundingClientRect`,
 *  porque los primeros no los toca el zoom y los segundos sí: alinear al 50 %
 *  con medidas de pantalla dejaría las tablas a mitad de camino. */
function dzCaja(tbl) {
  const p = tblPos(tbl);
  const card = document.querySelector(`.dz-table[data-id="${tbl.id}"]`);
  return {
    tbl,
    x: p.x,
    y: p.y,
    w: card ? card.offsetWidth : 220,
    h: card ? card.offsetHeight : 90,
  };
}

/** Alinea las tablas marcadas.
 *
 *  La referencia es el BORDE del grupo y no la tabla principal: al marcar
 *  cinco tablas con el recuadro no hay ninguna que sea «la buena», y tomar la
 *  última pulsada haría que el mismo botón diera resultados distintos según el
 *  orden en que se marcaron. */
function dzAlinear(como) {
  const cajas = dzTablasMarcadas().map(dzCaja);
  if (cajas.length < 2) return;
  const izq = Math.min(...cajas.map((c) => c.x));
  const der = Math.max(...cajas.map((c) => c.x + c.w));
  const arr = Math.min(...cajas.map((c) => c.y));
  const aba = Math.max(...cajas.map((c) => c.y + c.h));
  for (const c of cajas) {
    let { x, y } = c;
    if (como === "izq") x = izq;
    else if (como === "der") x = der - c.w;
    else if (como === "arr") y = arr;
    else if (como === "aba") y = aba - c.h;
    else if (como === "cenv") x = Math.round((izq + der) / 2 - c.w / 2);
    else if (como === "cenh") y = Math.round((arr + aba) / 2 - c.h / 2);
    setTblPos(c.tbl, Math.max(0, Math.round(x)), Math.max(0, Math.round(y)));
  }
  saveDesign();
  renderDesigner();
}

/** Reparte el hueco entre las marcadas a partes iguales.
 *
 *  Las de los extremos no se mueven —son las que marcan el hueco— y las de en
 *  medio se recolocan dejando el MISMO espacio entre tarjetas. Es el espacio
 *  entre bordes y no entre esquinas: con tarjetas de anchos distintos, repartir
 *  las esquinas deja huecos desiguales a la vista, que es justo lo que se
 *  quería arreglar. */
function dzRepartir(eje) {
  const cajas = dzTablasMarcadas().map(dzCaja);
  if (cajas.length < 3) return; // con dos no hay nada que repartir
  const hor = eje === "h";
  cajas.sort((a, b) => (hor ? a.x - b.x : a.y - b.y));
  const tam = (c) => (hor ? c.w : c.h);
  const ini = hor ? cajas[0].x : cajas[0].y;
  const ultima = cajas[cajas.length - 1];
  const fin = (hor ? ultima.x + ultima.w : ultima.y + ultima.h);
  const ocupado = cajas.reduce((n, c) => n + tam(c), 0);
  const hueco = (fin - ini - ocupado) / (cajas.length - 1);
  let donde = ini;
  for (const c of cajas) {
    const v = Math.max(0, Math.round(donde));
    setTblPos(c.tbl, hor ? v : c.x, hor ? c.y : v);
    donde += tam(c) + hueco;
  }
  saveDesign();
  renderDesigner();
}

/** El recuadro de selección: se arrastra sobre el lienzo vacío y se queda con
 *  las tablas que toca.
 *
 *  Toca, no contiene: en ERwin basta con rozar una tabla para llevársela, y
 *  exigir rodearla entera obliga a barridos enormes en un modelo apretado. */
function dzEmpiezaBanda(e) {
  const zona = document.getElementById("dz-scale");
  if (!zona) return;
  const ini = dzPunto(e);
  const banda = document.createElement("div");
  banda.className = "dz-banda";
  zona.appendChild(banda);
  const pinta = (p) => {
    banda.style.left = Math.min(ini.x, p.x) + "px";
    banda.style.top = Math.min(ini.y, p.y) + "px";
    banda.style.width = Math.abs(p.x - ini.x) + "px";
    banda.style.height = Math.abs(p.y - ini.y) + "px";
  };
  pinta(ini);
  let movido = false;
  const move = (ev) => {
    const p = dzPunto(ev);
    if (Math.abs(p.x - ini.x) > 3 || Math.abs(p.y - ini.y) > 3) movido = true;
    pinta(p);
    if (!movido) return;
    const caja = {
      x1: Math.min(ini.x, p.x), y1: Math.min(ini.y, p.y),
      x2: Math.max(ini.x, p.x), y2: Math.max(ini.y, p.y),
    };
    const dentro = dzVisible().filter((t) => {
      const c = dzCaja(t);
      return c.x < caja.x2 && caja.x1 < c.x + c.w && c.y < caja.y2 && caja.y1 < c.y + c.h;
    });
    dzVarias = new Set(dentro.map((t) => t.id));
    dzSel = dentro.length ? { kind: "table", id: dentro[0].id } : null;
    marcarSeleccion();
    // La cuenta se refresca MIENTRAS se barre: es lo que dice cuantas te vas a
    // llevar, y verla con el numero de antes enganiaria justo cuando hace
    // falta. El arbol no, que rehacerlo entero en cada movimiento del raton
    // cuesta demasiado para lo poco que aporta a medio barrido.
    renderStatus();
  };
  const up = () => {
    document.removeEventListener("mousemove", move);
    document.removeEventListener("mouseup", up);
    banda.remove();
    // Un clic seco en el vacío no es un recuadro: es soltar la selección.
    if (!movido) { dzVarias = new Set(); dzSel = null; marcarSeleccion(); }
    renderTree();
    renderStatus();
  };
  document.addEventListener("mousemove", move);
  document.addEventListener("mouseup", up);
}

// Con la herramienta de tabla armada, se pulsa en el lienzo y la tabla nace
// ahí. Es la diferencia entre colocar y que te la coloquen: el botón «+ Tabla»
// la deja donde le toca por orden, y en un modelo grande eso casi nunca es
// donde la quieres.
document.getElementById("design-canvas").addEventListener("mousedown", (e) => {
  // El de en medio y espacio + el izquierdo mueven el lienzo, tambien encima de
  // una tabla: si solo valiera en el hueco, en un modelo apretado no hay hueco.
  if (e.button === 1 || (dzEspacio && e.button === 0)) { dzArrastraLienzo(e); return; }
  if (e.target.closest(".dz-table")) return;
  if (dzTool === "select" && e.button === 0) {
    // El izquierdo a secas MUEVE el lienzo, que es lo que se hace casi siempre
    // en un modelo que no cabe en la pantalla. El marco de seleccion pasa a
    // Mayus: se usa mucho menos, y el que lo necesita lo busca; el que quiere
    // moverse no busca nada, arrastra.
    if (e.shiftKey) { dzEmpiezaBanda(e); return; }
    dzArrastraLienzo(e);
    return;
  }
  if (dzTool !== "table") return;
  const p = dzPunto(e);
  const nueva = {
    id: "t" + design.seq++,
    name: "tabla_" + (design.tables.length + 1),
    schema: dz?.default_schema || "",
    x: Math.max(0, Math.round(p.x)),
    y: Math.max(0, Math.round(p.y)),
    columns: [newPkColumn()],
  };
  design.tables.push(nueva);
  dzJoinArea(nueva);
  // Dentro de un area, la posicion donde se solto es la de ESA area.
  setTblPos(nueva, nueva.x, nueva.y);
  saveDesign();
  renderDesigner();
  dzSetTool("select");
});

// El navegador pone su propio desplazamiento automatico en el boton de en
// medio; sin esto sale su icono y el arrastre no llega.
document.getElementById("design-canvas").addEventListener("auxclick", (e) => {
  if (e.button === 1) e.preventDefault();
});

// El mapa: una pulsacion lleva la vista ahi, y se puede seguir arrastrando.
document.getElementById("dz-map").addEventListener("mousedown", (e) => {
  e.preventDefault();
  document.body.classList.add("dz-map-drag");
  dzMapaVaA(e);
  const mueve = (ev) => dzMapaVaA(ev);
  const suelta = () => {
    document.removeEventListener("mousemove", mueve);
    document.removeEventListener("mouseup", suelta);
    document.body.classList.remove("dz-map-drag");
  };
  document.addEventListener("mousemove", mueve);
  document.addEventListener("mouseup", suelta);
});
document.getElementById("design-canvas").addEventListener("scroll", dzMapaVista, { passive: true });
document.getElementById("dz-map-btn").addEventListener("click", () => {
  const mapa = document.getElementById("dz-map");
  try { localStorage.setItem("schemir.mapa", mapa.hidden ? "1" : "0"); } catch {}
  dzPintaMapa();
});

// Ctrl + rueda, que es como se hace el zoom en todas partes. Sin Ctrl la rueda
// desplaza el lienzo, que es lo que uno espera al mirar un modelo largo.
document.getElementById("design-canvas").addEventListener("wheel", (e) => {
  if (!e.ctrlKey && !e.metaKey) return;
  e.preventDefault();
  const r = e.currentTarget.getBoundingClientRect();
  dzZoomHacia(e.clientX - r.left, e.clientY - r.top, dzZoom * (e.deltaY < 0 ? 1.1 : 1 / 1.1));
}, { passive: false });

// Espacio apretado = modo mano, como en cualquier programa de dibujo.
document.addEventListener("keyup", (e) => {
  if (e.code !== "Space") return;
  dzEspacio = false;
  document.body.classList.remove("dz-pan-ready");
});

// Las flechas mueven la vista, que es lo que se pide al mirar un modelo que no
// cabe. Con Mayus, a zancadas.
document.addEventListener("keydown", (e) => {
  const d = document.getElementById("designer");
  if (!d || d.hidden || document.querySelector(".dz-modal-back")) return;
  // Ni dentro de un campo ni con Ctrl: alli las flechas y el espacio son del
  // campo y de los atajos, no del lienzo.
  const f = document.activeElement;
  if (f && (f.tagName === "INPUT" || f.tagName === "TEXTAREA" || f.tagName === "SELECT" || f.isContentEditable)) return;
  if (e.ctrlKey || e.metaKey || e.altKey) return;

  if (e.code === "Space" && !e.repeat) {
    // Encima de un boton, el espacio es del boton: quitarselo dejaria la barra
    // de herramientas sin teclado.
    if (f && (f.tagName === "BUTTON" || f.tagName === "A" || f.getAttribute("role") === "button")) return;
    e.preventDefault();
    dzEspacio = true;
    document.body.classList.add("dz-pan-ready");
    return;
  }
  const paso = e.shiftKey ? 320 : 70;
  const d2 = { ArrowLeft: [-paso, 0], ArrowRight: [paso, 0], ArrowUp: [0, -paso], ArrowDown: [0, paso] }[e.key];
  if (!d2) return;
  const canvas = document.getElementById("design-canvas");
  if (!canvas) return;
  e.preventDefault();
  canvas.scrollLeft += d2[0];
  canvas.scrollTop += d2[1];
});

document.addEventListener("keydown", (e) => {
  if (!(e.ctrlKey || e.metaKey)) return;
  const d = document.getElementById("designer");
  if (!d || d.hidden) return;
  if (document.querySelector(".dz-modal-back")) return;
  const foco = document.activeElement;
  if (foco && (foco.tagName === "INPUT" || foco.tagName === "TEXTAREA" || foco.isContentEditable)) return;
  // `+` llega como "+" o como "=" segun el teclado, y del numerico como "Add".
  if (e.key === "+" || e.key === "=" || e.key === "Add") { e.preventDefault(); dzZoomPaso(1.25); }
  else if (e.key === "-" || e.key === "_" || e.key === "Subtract") { e.preventDefault(); dzZoomPaso(0.8); }
  else if (e.key === "0") { e.preventDefault(); dzSetZoom(1); }
});

// Escape desarma la herramienta. Un modal se queda con su propio Escape, y
// mientras hay uno abierto no hay ninguna armada, así que no se pisan.
document.addEventListener("keydown", (e) => {
  if (e.key !== "Escape" || dzTool === "select") return;
  if (document.querySelector(".dz-modal-back")) return;
  dzSetTool("select");
});

// Ctrl+Z y Ctrl+Y. No se escucha mientras se escribe en una caja ni con un
// dialogo abierto: ahi Ctrl+Z es el de la caja, que es lo que uno espera, y
// deshacer el modelo entero por debajo de un dialogo abierto lo dejaria
// enseniando una tabla que ya no existe.
document.addEventListener("keydown", (e) => {
  if (!e.ctrlKey && !e.metaKey) return;
  const k = e.key.toLowerCase();
  if (k !== "z" && k !== "y" && k !== "e" && k !== "c" && k !== "v") return;
  const d = document.getElementById("designer");
  if (!d || d.hidden) return;
  if (document.querySelector(".dz-modal-back")) return;
  const foco = document.activeElement;
  if (foco && (foco.tagName === "INPUT" || foco.tagName === "TEXTAREA" || foco.isContentEditable)) return;
  e.preventDefault();
  // Ctrl+E y no Ctrl+A para marcar todas: Ctrl+A es «seleccionar todo el
  // texto» en cualquier caja, y robarselo aqui dentro confunde mas que ayuda.
  if (k === "c") dzCopiar();
  else if (k === "v") dzPegar();
  else if (k === "e") dzMarcarTodas();
  else if (k === "y" || (k === "z" && e.shiftKey)) dzRehacer();
  else dzDeshacer();
});

document.getElementById("rel-add").addEventListener("click", async () => {
  if (design.tables.length < 1) return;
  const hija = design.tables[0];
  const padre = design.tables[1] || design.tables[0];
  await askRelation(hija, hija.columns[0], padre, padre.columns.find((c) => c.pk));
});

// ── El ancho del panel del modelo ───────────────────────────────────────────
// Es una preferencia de la VENTANA, no del modelo: no viaja en el XML, porque
// quien abre el modelo en otra pantalla quiere el ancho de SU pantalla.
const DZ_TREE_W = 236;
function setTreeWidth(px) {
  const aside = document.querySelector(".dz-tree");
  if (!aside) return;
  const w = Math.max(170, Math.min(640, Math.round(px)));
  aside.style.flexBasis = w + "px";
  try { localStorage.setItem("schemir.treeW", String(w)); } catch {}
}
(function montarAgarradera() {
  const grip = document.getElementById("dz-tree-grip");
  const aside = document.querySelector(".dz-tree");
  if (!grip || !aside) return;
  const guardado = Number(localStorage.getItem("schemir.treeW"));
  if (guardado) aside.style.flexBasis = Math.max(170, Math.min(640, guardado)) + "px";

  grip.addEventListener("mousedown", (e) => {
    e.preventDefault();
    const x0 = e.clientX;
    const w0 = aside.getBoundingClientRect().width;
    const mover = (ev) => {
      setTreeWidth(w0 + (ev.clientX - x0));
      // Las lineas del lienzo se dibujan sobre coordenadas de pantalla, asi que
      // al moverse el lienzo hay que volver a trazarlas.
      drawDesignEdges();
    };
    const soltar = () => {
      document.removeEventListener("mousemove", mover);
      document.removeEventListener("mouseup", soltar);
      document.body.classList.remove("dz-tree-resizing");
    };
    document.addEventListener("mousemove", mover);
    document.addEventListener("mouseup", soltar);
    document.body.classList.add("dz-tree-resizing");
  });
  // Doble clic: vuelve al de siempre, que es la salida cuando uno se pasa.
  grip.addEventListener("dblclick", () => { setTreeWidth(DZ_TREE_W); drawDesignEdges(); });
})();

async function modeloNuevo() {
  let ok = false;
  try { ok = await askConfirm(t("dz.clearConfirm")); } catch { ok = false; }
  if (!ok) return;
  dzSoltarSeleccion();
  design = migrateDesign({ tables: [], relations: [], schemas: [], domains: [], seq: 1, dialect: design.dialect, version: design.version });
  saveDesign();
  renderDesigner();
  document.getElementById("design-output").hidden = true;
}

// ── Menus: un desplegable, con submenus ─────────────────────────────────────
// Solo puede haber UNO abierto en todo el programa. Tenerlo en una variable de
// modulo y no dentro de cada boton es lo que permite que, con un menu abierto,
// pasar por encima de otro lo cambie —que es como se comporta una barra de
// menus de verdad— sin que los botones tengan que conocerse entre si.
let dzMenuAbierto = null;

function dzCerrarMenu() {
  if (!dzMenuAbierto) return;
  dzMenuAbierto.caja.remove();
  dzMenuAbierto.btn.classList.remove("abierto");
  dzMenuAbierto = null;
  document.removeEventListener("mousedown", dzFueraMenu, true);
  document.removeEventListener("keydown", dzTeclaMenu, true);
  window.removeEventListener("resize", dzCerrarMenu);
}
function dzFueraMenu(e) {
  if (!dzMenuAbierto) return;
  if (!dzMenuAbierto.caja.contains(e.target) && !dzMenuAbierto.btn.contains(e.target)) dzCerrarMenu();
}
function dzTeclaMenu(e) {
  if (e.key === "Escape") { e.preventDefault(); dzCerrarMenu(); }
}

/** Pinta una lista de opciones y devuelve su caja.
 *
 *  Se llama a si misma para los submenus, asi que un submenu puede tener otro
 *  sin que haya nada que cambiar. Las opciones llegan ya resueltas: quien abre
 *  el menu las pide en ese momento, de modo que «Guardar» sale apagado o no
 *  segun como este el modelo AL ABRIRLO y no segun como estaba al arrancar. */
function dzPintarLista(items, clase) {
  const caja = document.createElement("div");
  caja.className = clase || "dz-menu";
  let fly = null;
  for (const o of items) {
    if (!o) {
      const hr = document.createElement("div");
      hr.className = "dz-menu-sep";
      caja.appendChild(hr);
      continue;
    }
    const it = document.createElement("button");
    it.type = "button";
    it.className = "dz-menu-it" + (o.on ? " marcado" : "");
    it.disabled = !!o.off;
    const tt = document.createElement("span");
    tt.className = "dz-menu-t";
    tt.textContent = o.label;
    it.appendChild(tt);
    if (o.hint) {
      const hh = document.createElement("span");
      hh.className = "dz-menu-h";
      hh.textContent = o.hint;
      it.appendChild(hh);
    }
    if (o.sub) {
      const ch = document.createElement("span");
      ch.className = "dz-menu-ch";
      ch.textContent = "\u203a";
      it.appendChild(ch);
      it.setAttribute("aria-haspopup", "true");
    }
    it.addEventListener("mouseenter", () => {
      // Cada vez que el raton entra en OTRA opcion se cierra el submenu que
      // hubiera. Entrar en el propio submenu no dispara esto, asi que se queda
      // abierto mientras se recorre, que es lo que uno espera.
      if (fly) { fly.remove(); fly = null; }
      if (!o.sub || o.off) return;
      const sub = dzPintarLista(o.sub(), "dz-menu dz-submenu");
      caja.appendChild(sub);
      sub.style.left = Math.round(caja.getBoundingClientRect().width - 4) + "px";
      sub.style.top = Math.round(it.offsetTop - 5) + "px";
      const s = sub.getBoundingClientRect();
      if (s.right > window.innerWidth - 8) sub.style.left = Math.round(4 - s.width) + "px";
      if (s.bottom > window.innerHeight - 8) {
        sub.style.top = Math.round(it.offsetTop - 5 - (s.bottom - window.innerHeight + 8)) + "px";
      }
      fly = sub;
    });
    if (!o.sub) it.addEventListener("click", () => { dzCerrarMenu(); o.run(); });
    caja.appendChild(it);
  }
  return caja;
}

function dzAbrirMenu(btn, items) {
  const eraEste = dzMenuAbierto && dzMenuAbierto.btn === btn;
  dzCerrarMenu();
  if (eraEste) return;
  const caja = dzPintarLista(items);
  const r = btn.getBoundingClientRect();
  caja.style.left = Math.round(r.left) + "px";
  caja.style.top = Math.round(r.bottom + 4) + "px";
  document.body.appendChild(caja);
  // Recolocado si se sale de la ventana: la barra llega al borde derecho y un
  // menu abierto en el ultimo boton se saldria siempre.
  const c = caja.getBoundingClientRect();
  if (c.right > window.innerWidth - 8) caja.style.left = Math.round(window.innerWidth - c.width - 8) + "px";
  if (c.bottom > window.innerHeight - 8) caja.style.top = Math.round(r.top - c.height - 4) + "px";
  btn.classList.add("abierto");
  dzMenuAbierto = { btn, caja };
  document.addEventListener("mousedown", dzFueraMenu, true);
  document.addEventListener("keydown", dzTeclaMenu, true);
  window.addEventListener("resize", dzCerrarMenu);
}

/** Cuelga un desplegable de un boton suelto. */
function dzMenu(btn, opciones) {
  if (!btn) return;
  btn.addEventListener("click", () => dzAbrirMenu(btn, opciones()));
}

/** Monta una barra de menus. */
function dzMenuBar(caja, menus) {
  if (!caja) return;
  caja.innerHTML = "";
  for (const m of menus) {
    const b = document.createElement("button");
    b.type = "button";
    b.className = "dz-mb-btn";
    // La etiqueta lleva `data-i18n` para que la traduzca el mismo recorrido que
    // traduce el resto del HTML; las OPCIONES se traducen solas porque se piden
    // con `t()` cada vez que se abre el menu.
    b.dataset.i18n = m.clave;
    b.textContent = t(m.clave);
    b.addEventListener("click", () => dzAbrirMenu(b, m.items()));
    b.addEventListener("mouseenter", () => {
      if (dzMenuAbierto && dzMenuAbierto.btn !== b) dzAbrirMenu(b, m.items());
    });
    caja.appendChild(b);
  }
}

// ── Modelos de ejemplo ──────────────────────────────────────────────────────
/** El tipo de un ejemplo, traducido al del motor que este puesto.
 *
 *  Los ejemplos NO llevan un motor dentro: se arman contra el catalogo del que
 *  haya elegido. Un ejemplo que trae `uniqueidentifier` y se carga en PostgreSQL
 *  no es un ejemplo, es un modelo con cinco errores, y lo primero que uno ve al
 *  probar el programa no puede ser la rama de problemas en rojo. */
function ejTipo(k) {
  const buscar = (...n) => n.map(dzFind).find(Boolean);
  switch (k) {
    // La clave es un identificador unico, no un numero que va subiendo: se pide
    // el tipo al catalogo del motor, que es quien sabe como se llama ahi.
    // `uniqueidentifier` en SQL Server, `uuid` en PostgreSQL, `char(36)` en
    // MySQL. SQLite no tiene tipo uuid NI generador, asi que ahi cae en texto y
    // el valor lo pone quien inserta: es lo que se hace de verdad, y mentirle
    // al modelo con un contador seria peor.
    case "clave": return (dz?.uuid_types || []).map(dzFind).find(Boolean) || buscar("varchar", "text");
    case "entero": return buscar("int", "integer");
    case "dinero": return buscar("decimal", "numeric", "double precision", "real");
    case "fecha": return buscar("datetime2", "timestamp", "datetime", "date", "text");
    // `boolean` ANTES que `bit`: en PostgreSQL `bit` es una cadena de bits y no
    // un si/no, asi que buscarlo primero daria el tipo equivocado justo ahi.
    case "bool": return buscar("boolean", "bit", "tinyint", "integer");
    default: return buscar("varchar", "text");
  }
}

/** La funcion que da la fecha de ahora, que se llama distinto en cada motor. */
function ejAhora() {
  if (design.dialect === "sqlserver") return "GETDATE()";
  if (design.dialect === "postgres") return "now()";
  return "CURRENT_TIMESTAMP";
}

/** El texto de un ejemplo en el idioma que este puesto.
 *
 *  Los NOMBRES FISICOS de los ejemplos son siempre ingleses, porque son codigo:
 *  acaban en un script que se ejecuta y que lee cualquiera. Lo que cambia de
 *  idioma es la capa de encima —el nombre logico y la definicion—, que es
 *  exactamente para lo que esa capa esta. */
function ejTexto(v) {
  if (!v) return "";
  if (typeof v === "string") return v;
  return v[lang] || v.es || "";
}

const DZ_EJEMPLOS = [
  {
    id: "seguridad", clave: "dz.ejSeguridad", hint: "dz.ejSeguridadHint",
    tablas: [
      // `app_user` y no `user`: `user` es palabra reservada en PostgreSQL y en
      // SQL Server. Schemir la entrecomilla y el script corre igual, pero una
      // tabla que hay que entrecomillar SIEMPRE es una tabla incomoda de por
      // vida, y el ejemplo esta para ensenar eso tambien.
      { n: "app_user", x: 40, y: 40, color: "azul",
        logical: { es: "Usuario", en: "User" },
        note: { es: "Quien entra al sistema. No se borra nunca: se marca inactivo, porque sus filas siguen nombradas en todo lo que hizo.",
                en: "Whoever signs in. Never deleted: it gets marked inactive, because its rows are still named by everything it did." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "email", k: "texto", a: 160, nn: true,
            logical: { es: "Correo", en: "Email" },
            note: { es: "Con el que entra. No se repite.", en: "The one it signs in with. No duplicates." } },
          { n: "password_hash", k: "texto", a: 200, nn: true,
            logical: { es: "Clave", en: "Password" },
            note: { es: "El resumen de la clave, nunca la clave", en: "The hash of the password, never the password" } },
          { n: "full_name", k: "texto", a: 120, logical: { es: "Nombre", en: "Full name" } },
          { n: "is_active", k: "bool", def: "@si",
            logical: { es: "Activo", en: "Active" },
            note: { es: "En falso no deja entrar y conserva el historial", en: "When false it blocks sign-in and keeps the history" } },
          { n: "created_at", k: "fecha", def: "@ahora", logical: { es: "Fecha de alta", en: "Created at" } },
        ],
        ix: [{ u: true, c: ["email"] }],
        chk: [{ n: "ck_app_user_email", e: "email LIKE '%@%'" }] },
      { n: "role", x: 520, y: 40, color: "verde",
        logical: { es: "Rol", en: "Role" },
        note: { es: "Un puesto o una función. Los permisos se dan al rol y no a la persona.",
                en: "A job or a function. Permissions are granted to the role, not to the person." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "name", k: "texto", a: 60, nn: true, logical: { es: "Nombre", en: "Name" } },
          { n: "description", k: "texto", a: 200, logical: { es: "Descripción", en: "Description" } },
        ],
        ix: [{ u: true, c: ["name"] }] },
      { n: "permission", x: 960, y: 40, color: "naranja",
        logical: { es: "Permiso", en: "Permission" },
        note: { es: "Una cosa concreta que se puede hacer, nombrada con una clave: sales.create, sales.void.",
                en: "One concrete thing that can be done, named by a code: sales.create, sales.void." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "code", k: "texto", a: 80, nn: true,
            logical: { es: "Clave", en: "Code" },
            note: { es: "módulo.accion, en minúsculas", en: "module.action, lowercase" } },
          { n: "description", k: "texto", a: 200, logical: { es: "Descripción", en: "Description" } },
        ],
        ix: [{ u: true, c: ["code"] }] },
      { n: "user_role", x: 280, y: 380,
        logical: { es: "Rol del usuario", en: "User role" },
        note: { es: "Qué roles tiene cada usuario. La clave son las dos columnas juntas, que es lo que impide darle dos veces el mismo rol.",
                en: "Which roles each user has. The key is both columns together, which is what stops the same role being granted twice." },
        cols: [
          { n: "user_id", k: "clave", pk: true },
          { n: "role_id", k: "clave", pk: true },
          { n: "granted_at", k: "fecha", def: "@ahora", logical: { es: "Desde", en: "Granted at" } },
        ],
        // La clave ya ordena por usuario; para ir del rol a sus usuarios hace
        // falta este, o se recorre la tabla entera.
        ix: [{ c: ["role_id"] }] },
      { n: "role_permission", x: 740, y: 380,
        logical: { es: "Permiso del rol", en: "Role permission" },
        note: { es: "Qué puede hacer cada rol. Mismo reparto que la de al lado.",
                en: "What each role can do. Same arrangement as the one beside it." },
        cols: [
          { n: "role_id", k: "clave", pk: true },
          { n: "permission_id", k: "clave", pk: true },
        ],
        ix: [{ c: ["permission_id"] }] },
    ],
    rels: [
      { de: "user_role", a: "app_user", cols: [["user_id", "id"]], del: "CASCADE",
        v: { es: "tiene", en: "has" }, vi: { es: "es de", en: "belongs to" } },
      { de: "user_role", a: "role", cols: [["role_id", "id"]],
        v: { es: "se da a", en: "is granted to" }, vi: { es: "tiene", en: "has" } },
      { de: "role_permission", a: "role", cols: [["role_id", "id"]], del: "CASCADE",
        v: { es: "tiene", en: "has" }, vi: { es: "es de", en: "belongs to" } },
      { de: "role_permission", a: "permission", cols: [["permission_id", "id"]],
        v: { es: "se da a", en: "is granted to" }, vi: { es: "tiene", en: "has" } },
    ],
  },
  {
    id: "ventas", clave: "dz.ejVentas", hint: "dz.ejVentasHint",
    tablas: [
      { n: "customer", x: 40, y: 40, color: "azul",
        logical: { es: "Cliente", en: "Customer" },
        note: { es: "A quien se le vende.", en: "Whoever we sell to." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "tax_id", k: "texto", a: 20, logical: { es: "RUC", en: "Tax id" } },
          { n: "legal_name", k: "texto", a: 200, nn: true, logical: { es: "Razón social", en: "Legal name" } },
          { n: "created_at", k: "fecha", def: "@ahora", logical: { es: "Fecha de alta", en: "Created at" } },
        ],
        ix: [{ u: true, c: ["tax_id"] }] },
      // `sales_order` y no `order`: ORDER es reservada en los cuatro motores.
      { n: "sales_order", x: 460, y: 40, color: "verde",
        logical: { es: "Pedido de venta", en: "Sales order" },
        note: { es: "Una venta cerrada. Una fila por pedido; lo que se vendió va en las líneas.",
                en: "One closed sale. One row per order; what was sold goes in the lines." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "customer_id", k: "clave", nn: true },
          { n: "ordered_at", k: "fecha", def: "@ahora",
            logical: { es: "Fecha", en: "Ordered at" },
            note: { es: "Cuando se cerró, no cuando se grabó", en: "When it was closed, not when it was saved" } },
          { n: "status", k: "texto", a: 1, def: "'O'",
            logical: { es: "Estado", en: "Status" },
            note: { es: "O abierto, C cerrado, X anulado", en: "O open, C closed, X voided" } },
        ],
        ix: [{ c: ["customer_id"] }],
        chk: [{ n: "ck_sales_order_status", e: "status IN ('O','C','X')" }] },
      { n: "order_line", x: 460, y: 400,
        logical: { es: "Línea del pedido", en: "Order line" },
        note: { es: "Lo que lleva un pedido. La clave lleva dentro la del pedido: una línea no existe sin su pedido.",
                en: "What an order carries. Its key carries the order's inside it: a line does not exist without its order." },
        cols: [
          { n: "order_id", k: "clave", pk: true },
          { n: "line_id", k: "clave", pk: true, logical: { es: "Línea", en: "Line" } },
          { n: "line_no", k: "entero", nn: true,
            logical: { es: "Número de línea", en: "Line number" },
            note: { es: "El orden en que se lee el pedido. Ordena, no identifica: identificar es cosa de line_id.",
                    en: "The order the lines are read in. It sorts, it does not identify: identifying is line_id's job." } },
          { n: "product_id", k: "clave", nn: true },
          { n: "quantity", k: "entero", def: "1", logical: { es: "Cantidad", en: "Quantity" } },
          { n: "unit_price", k: "dinero", a: 18, b: 2, def: "0",
            logical: { es: "Precio", en: "Unit price" },
            note: { es: "El del momento de la venta, no el de hoy", en: "The one at the time of the sale, not today's" } },
        ],
        ix: [{ c: ["product_id"] }, { u: true, c: ["order_id", "line_no"] }],
        chk: [{ n: "ck_order_line_quantity", e: "quantity > 0" }] },
      { n: "product", x: 900, y: 400, color: "naranja",
        logical: { es: "Producto", en: "Product" },
        note: { es: "Lo que se vende.", en: "What gets sold." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "sku", k: "texto", a: 40, nn: true, logical: { es: "Código", en: "SKU" } },
          { n: "name", k: "texto", a: 200, nn: true, logical: { es: "Nombre", en: "Name" } },
          { n: "list_price", k: "dinero", a: 18, b: 2, def: "0", logical: { es: "Precio de lista", en: "List price" } },
        ],
        ix: [{ u: true, c: ["sku"] }],
        chk: [{ n: "ck_product_price", e: "list_price >= 0" }] },
    ],
    rels: [
      { de: "sales_order", a: "customer", cols: [["customer_id", "id"]],
        v: { es: "es de", en: "is placed by" }, vi: { es: "hace", en: "places" } },
      { de: "order_line", a: "sales_order", cols: [["order_id", "id"]], del: "CASCADE",
        v: { es: "es de", en: "belongs to" }, vi: { es: "lleva", en: "contains" } },
      { de: "order_line", a: "product", cols: [["product_id", "id"]],
        v: { es: "vende", en: "sells" }, vi: { es: "se vende en", en: "is sold in" } },
    ],
  },
  {
    id: "contenido", clave: "dz.ejContenido", hint: "dz.ejContenidoHint",
    tablas: [
      { n: "author", x: 40, y: 40, color: "azul",
        logical: { es: "Autor", en: "Author" },
        note: { es: "Quien escribe.", en: "Whoever writes." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "name", k: "texto", a: 120, nn: true, logical: { es: "Nombre", en: "Name" } },
          { n: "email", k: "texto", a: 160, logical: { es: "Correo", en: "Email" } },
        ],
        ix: [{ u: true, c: ["email"] }] },
      { n: "article", x: 460, y: 40, color: "verde",
        logical: { es: "Artículo", en: "Article" },
        note: { es: "Un texto publicado o por publicar.", en: "A text published or waiting to be." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "author_id", k: "clave", nn: true },
          { n: "title", k: "texto", a: 200, nn: true, logical: { es: "Título", en: "Title" } },
          { n: "body", k: "texto", a: 4000, logical: { es: "Cuerpo", en: "Body" } },
          { n: "is_published", k: "bool", def: "@no", logical: { es: "Publicado", en: "Published" } },
          { n: "published_at", k: "fecha", def: "@ahora", logical: { es: "Fecha", en: "Published at" } },
        ],
        ix: [{ c: ["author_id", "published_at"] }] },
      { n: "tag", x: 920, y: 40, color: "naranja",
        logical: { es: "Etiqueta", en: "Tag" },
        note: { es: "Cómo se clasifica un artículo.", en: "How an article gets classified." },
        cols: [
          { n: "id", k: "clave", pk: true },
          { n: "name", k: "texto", a: 60, nn: true, logical: { es: "Nombre", en: "Name" } },
        ],
        ix: [{ u: true, c: ["name"] }] },
      { n: "article_tag", x: 680, y: 380,
        logical: { es: "Etiqueta del artículo", en: "Article tag" },
        note: { es: "Qué etiquetas lleva cada artículo. Las dos columnas son la clave.",
                en: "Which tags each article carries. Both columns are the key." },
        cols: [
          { n: "article_id", k: "clave", pk: true },
          { n: "tag_id", k: "clave", pk: true },
        ],
        ix: [{ c: ["tag_id"] }] },
    ],
    rels: [
      { de: "article", a: "author", cols: [["author_id", "id"]],
        v: { es: "lo escribe", en: "is written by" }, vi: { es: "escribe", en: "writes" } },
      { de: "article_tag", a: "article", cols: [["article_id", "id"]], del: "CASCADE",
        v: { es: "es de", en: "belongs to" }, vi: { es: "lleva", en: "carries" } },
      { de: "article_tag", a: "tag", cols: [["tag_id", "id"]],
        v: { es: "usa", en: "uses" }, vi: { es: "clasifica", en: "classifies" } },
    ],
  },
];

/** Arma un ejemplo contra el motor que este puesto. */
function ejConstruir(ej) {
  const d = {
    tables: [], relations: [], schemas: [], domains: [], areas: [], area: "",
    naming: null, seq: 1, dialect: design.dialect, version: design.version, view: design.view,
  };
  const porNombre = new Map();
  for (const ts of ej.tablas) {
    // En una tabla de cruce la foranea TAMBIEN es parte de la primaria, asi que
    // «es clave» no basta para decidir quien genera su valor: hay que mirar las
    // relaciones. El extremo hijo no genera nada, lo recibe del padre.
    const foraneas = new Set();
    for (const r of ej.rels) if (r.de === ts.n) for (const par of r.cols) foraneas.add(par[0]);
    const tbl = {
      id: "t" + d.seq++, name: ts.n, logical: ejTexto(ts.logical),
      schema: dz?.supports_schemas ? dz.default_schema : "",
      color: ts.color || "", note: ejTexto(ts.note),
      x: ts.x, y: ts.y, w: 0, h: 0,
      columns: [], indexes: [],
      checks: (ts.chk || []).map((k) => ({ name: k.n || "", expr: k.e })),
    };
    for (const cs of ts.cols) {
      const ty = ejTipo(cs.k);
      const nombreTipo = ty ? ty.name : "TEXT";
      const kind = ty && ty.args ? ty.args.kind || "plain" : "plain";
      // El contador solo donde el motor lo admite sobre ese tipo: en SQLite,
      // por ejemplo, solo sobre `INTEGER PRIMARY KEY`.
      const puedeContador = (dz?.identity_types || []).some((x) => x.toLowerCase() === nombreTipo.toLowerCase());
      // El generador de uuid solo en la PRIMARIA: la foranea lleva el MISMO
      // tipo, porque si no la relacion no cierra, pero su valor viene del padre
      // y no se genera aqui.
      const esClave = cs.k === "clave";
      const puedeUuid = esClave && !!dz?.uuid_default &&
        (dz.uuid_types || []).some((x) => x.toLowerCase() === nombreTipo.toLowerCase());
      let def = cs.def || "";
      if (def === "@ahora") def = ejAhora();
      else if (def === "@si" || def === "@no") {
        // El si/no se escribe segun el TIPO que haya salido, no segun el motor:
        // un `boolean` quiere `true` y un `bit` quiere `1`.
        const esBool = /^bool/i.test(nombreTipo);
        def = esBool ? (def === "@si" ? "true" : "false") : def === "@si" ? "1" : "0";
      }
      const col = {
        name: cs.n, logical: ejTexto(cs.logical), domain: "", type: nombreTipo,
        a: "", b: "",
        auto: cs.pk && puedeUuid && !foraneas.has(cs.n) ? "uuid" : cs.auto && puedeContador ? "identity" : "",
        def, note: ejTexto(cs.note), pk: !!cs.pk, nn: !!cs.nn || !!cs.pk,
      };
      // Un uuid en texto ocupa 36 caracteres con sus guiones; es lo que mide
      // `char(36)` de MySQL y lo que necesita el texto de SQLite.
      if ((kind === "length" || kind === "precision") && (cs.a || esClave)) col.a = String(cs.a || 36);
      if (kind === "precision_scale") { col.a = String(cs.a || 18); col.b = String(cs.b || 2); }
      tbl.columns.push(col);
    }
    for (const ix of ts.ix || []) tbl.indexes.push({ name: ix.n || "", unique: !!ix.u, cols: ix.c });
    d.tables.push(tbl);
    porNombre.set(ts.n, tbl.id);
  }
  for (const r of ej.rels) {
    d.relations.push({
      id: "r" + d.seq++, name: "",
      fromTable: porNombre.get(r.de), toTable: porNombre.get(r.a),
      cols: r.cols.map((p) => ({ from: p[0], to: p[1] })),
      // La frase pasa por `ejTexto` como el resto del texto: si las tablas se
      // llaman «Author» y «Article», la linea entre ellas no puede leerse «lo
      // escribe».
      onDelete: r.del || "", onUpdate: "", verb: ejTexto(r.v), verbInv: ejTexto(r.vi),
    });
  }
  return migrateDesign(d);
}

// ── Traerse una base de datos al disenador ──────────────────────────────────
// Lo que en ERwin se llama ingenieria inversa. El lector ya existia para
// comparar y sabe de los cuatro motores; lo que faltaba era traducir lo que
// devuelve al modelo del disenador.
//
// La conexion NO se vuelve a pedir: se usa la del comparador. Montar aqui un
// segundo formulario seria un segundo sitio donde escribir la contrasena, y
// dos sitios donde equivocarse de servidor.

/** La MISMA cosa escrita de otra manera.
 *
 *  PostgreSQL responde con `format_type`, que devuelve la grafia del estandar:
 *  una columna `varchar(200)` vuelve como «character varying(200)». No es otro
 *  tipo, es el mismo con su nombre largo, asi que reconocerlo es reconocer un
 *  sinonimo y no cambiar nada.
 *
 *  Donde se para la lista es lo que importa: aqui NO entran los modificadores.
 *  MySQL devuelve «int unsigned» por `COLUMN_TYPE`, y quitarle el `unsigned`
 *  para que encaje con `int` si cambiaria la columna —a la mitad del rango y
 *  con signo— sin avisar. Un tipo asi se deja tal cual: el script sale con el
 *  texto exacto, que es SQL correcto, y el validador dice que no lo conoce, que
 *  es verdad y se ve. */
const DZ_SINONIMOS = {
  "character varying": "varchar",
  "character": "char",
  "timestamp without time zone": "timestamp",
  "timestamp with time zone": "timestamptz",
  "time without time zone": "time",
  "time with time zone": "timetz",
  "bit varying": "varbit",
};

/** Parte un tipo ya formateado —«varchar(50)», «decimal(10,2)»— en el nombre y
 *  sus argumentos.
 *
 *  Si el motor devuelve un tipo que el catalogo no conoce se deja TAL CUAL en
 *  vez de cambiarlo por otro parecido: el validador lo marcara como
 *  desconocido, que es verdad y se ve, mientras que sustituirlo por lo que mas
 *  se le parezca seria cambiar el modelo sin decirlo. */
function dzTipoDeSql(txt) {
  const m = /^\s*(.+?)\s*(?:\(\s*([^)]*)\s*\))?\s*$/.exec(String(txt || ""));
  const base = m ? m[1].trim() : String(txt || "");
  const args = m && m[2] ? m[2].split(",").map((x) => x.trim()) : [];
  // `TINYINT(1)` es como MySQL ESCRIBE `BOOLEAN`: no es un tinyint con ancho de
  // presentacion 1, es la misma declaracion —`BOOLEAN` se analiza como
  // `TINYINT(1)`, mismo almacenamiento y mismo rango—, y es lo que devuelve el
  // lector por cada columna booleana. Sin esto, traerse una base de MySQL
  // marcaba con error todos sus booleanos. Al exportar vuelve a salir
  // `tinyint(1)`, asi que la vuelta es exacta.
  if (/^tinyint$/i.test(base) && args[0] === "1" && dzFind("boolean")) {
    return { type: dzFind("boolean").name, a: "", b: "" };
  }
  let ty = dzFind(base);
  if (!ty) {
    // El sinonimo solo vale si el catalogo del motor de ahora tiene de verdad
    // el tipo al que apunta: asi nunca puede meter uno que ese motor no tenga.
    const otro = DZ_SINONIMOS[base.toLowerCase()];
    if (otro) ty = dzFind(otro);
  }
  return { type: ty ? ty.name : base, a: args[0] || "", b: args[1] || "" };
}

/** Convierte un esquema leido de una base en un modelo del disenador. */
function esquemaAModelo(sch) {
  const d = {
    tables: [], relations: [], schemas: [], domains: [], areas: [], area: "",
    naming: null, seq: 1, dialect: design.dialect, version: design.version, view: design.view,
  };
  // Por nombre CALIFICADO: las foraneas y los indices vienen con
  // «esquema.tabla», y en una base con dos esquemas puede haber dos tablas que
  // se llamen igual.
  const porNombre = new Map();
  const califica = (t) => (t.schema ? t.schema + "." : "") + t.name;

  for (const t of sch.tables || []) {
    const tbl = {
      id: "t" + d.seq++, name: t.name, logical: "", schema: t.schema || "",
      color: "", note: "", x: 0, y: 0, w: 0, h: 0, columns: [], indexes: [], checks: [],
    };
    for (const c of [...(t.columns || [])].sort((a, b) => (a.ordinal || 0) - (b.ordinal || 0))) {
      const ty = dzTipoDeSql(c.data_type);
      tbl.columns.push({
        name: c.name, logical: "", domain: "", type: ty.type, a: ty.a, b: ty.b,
        // El motor dice SI se autogenera, no COMO lo llama el disenador: la
        // etiqueta la pone luego `dzAutoLabel` a partir del dialecto.
        auto: c.identity ? "identity" : "",
        def: c.default_value || "", note: "",
        pk: !!c.is_primary_key, nn: !c.is_nullable,
      });
    }
    d.tables.push(tbl);
    porNombre.set(califica(t), tbl);
  }

  for (const ix of sch.indexes || []) {
    const tbl = porNombre.get(ix.table);
    if (!tbl) continue;
    // Los que bautizo el motor entran SIN nombre: un nombre automatico no dice
    // nada y al exportar el motor destino pondra el suyo.
    tbl.indexes.push({ name: ix.system_named ? "" : ix.name || "", unique: !!ix.is_unique, cols: [...(ix.columns || [])] });
  }
  for (const ck of sch.checks || []) {
    const tbl = porNombre.get(ck.table);
    if (!tbl) continue;
    tbl.checks.push({ name: ck.system_named ? "" : ck.name || "", expr: ck.definition || "" });
  }
  for (const fk of sch.foreign_keys || []) {
    const hija = porNombre.get(fk.from_table);
    const padre = porNombre.get(fk.to_table);
    // Una foranea a una tabla que no se leyo no se inventa: sin los dos
    // extremos no hay relacion que dibujar.
    if (!hija || !padre) continue;
    d.relations.push({
      id: "r" + d.seq++, name: fk.system_named ? "" : fk.name || "",
      fromTable: hija.id, toTable: padre.id,
      cols: (fk.from_columns || []).map((x, i) => ({ from: x, to: (fk.to_columns || [])[i] || x })),
      onDelete: "", onUpdate: "", verb: "", verbInv: "",
    });
  }
  return migrateDesign(d);
}

/** Como se llama, para el menu, la conexion de un lado del comparador.
 *  Cadena vacia si ese lado no apunta a ninguna base todavia. */
/** El modelo del disenador, escrito como el `Schema` que lee el comparador.
 *
 *  Es el reverso de `esquemaAModelo`, y lo que importa no es traducir sino
 *  traducir IGUAL que escribe el lector del motor. El comparador compara
 *  CADENAS: un `varchar(50)` escrito de otra manera sale como diferencia
 *  aunque sea exactamente la misma columna. Por eso el tipo se compone con
 *  `fullType`, que ya es el espejo del `format_type` del nucleo.
 *
 *  `cfg` hace falta de verdad y no es un extra: en los motores sin esquemas el
 *  lector igualmente pone un nombre ahi, y hay que poner EL MISMO o todas las
 *  tablas pareceran estar solo en un lado. */
function modeloAEsquema(cfg) {
  const nombreEsquema = (t) => {
    // SQLite no tiene esquemas y su lector escribe «main».
    if (cfg.engine === "sqlite") return "main";
    // En MySQL el esquema ES la base, y eso es lo que escribe su lector.
    if (cfg.engine === "mysql") return cfg.database || "";
    return t.schema || dz?.default_schema || "";
  };
  const tables = dzVisible().map((t) => ({
    schema: nombreEsquema(t),
    name: t.name,
    // El modelo no le pone nombre a su clave primaria, y el comparador no lo
    // mira: compara que columnas la forman.
    pk_name: null,
    columns: t.columns.map((c, i) => ({
      name: c.name,
      data_type: fullType(c),
      // Una clave primaria es NOT NULL en cualquier motor, la marques o no.
      is_nullable: !(c.nn || c.pk),
      // `uuid` no es un contador: en la base es un DEFAULT, y asi hay que
      // escribirlo o la columna saldra distinta de la que ya existe.
      default_value: c.auto === "uuid" ? dz?.uuid_default || null : c.def || null,
      ordinal: i,
      is_primary_key: !!c.pk,
      identity: c.auto === "identity" ? { seed: 1, increment: 1, always: false } : null,
      // Si esto no fuera, compararse contra una base ya creada por este mismo
      // script diria que a la columna le SOBRA la expresion, y el script de
      // sincronizacion la quitaria para dejar una columna normal.
      computed: esCalc(c.auto)
        ? { expression: String(c.calc || "").trim(), persisted: c.auto === "calcStored" || design.dialect === "postgres" }
        : null,
    })),
  }));
  const califica = (t) => (nombreEsquema(t) ? nombreEsquema(t) + "." : "") + t.name;
  const porId = new Map(dzVisible().map((t) => [t.id, t]));
  const foreign_keys = dzVisibleRels()
    .map((r) => {
      const hija = porId.get(r.fromTable);
      const padre = porId.get(r.toTable);
      if (!hija || !padre) return null;
      return {
        name: r.name || "",
        // Sin nombre escrito a mano lo pone el motor, y el comparador lo sabe:
        // con `system_named` empareja por la FORMA de la foranea (tablas y
        // columnas) en vez de por el nombre. Asi que aqui no hay que inventar
        // ninguno, y mejor, porque el que inventara no seria el que el motor
        // acabo poniendo.
        system_named: !r.name,
        from_table: califica(hija),
        from_columns: (r.cols || []).map((c) => c.from),
        to_table: califica(padre),
        to_columns: (r.cols || []).map((c) => c.to),
      };
    })
    .filter(Boolean);
  const indexes = dzVisible().flatMap((t) =>
    (tblIndexes(t) || []).map((ix) => ({
      name: ix.name || "",
      system_named: !ix.name,
      table: califica(t),
      columns: [...(ix.cols || [])],
      is_unique: !!ix.unique,
      // Solo lo que este motor sabe decir. Mandar un INCLUDE donde no existe
      // haria que el comparador viese una diferencia que no se puede generar.
      include: dz?.index_include ? [...ixInclude(ix)] : [],
      filter: dz?.index_filter && ix.filter ? ix.filter : null,
      // Tan larga como las columnas, para que no se pueda descuadrar al otro
      // lado. El nucleo lo toleraria, pero aqui es gratis mandarlo cuadrado.
      descending: dz?.index_desc ? ix.cols.map((_, i) => ixDesc(ix, i)) : [],
    }))
  );
  // Las escritas a mano Y las que vienen de un dominio. Si estas no fueran,
  // compararse contra una base ya creada por este mismo script diria que a la
  // base le SOBRAN comprobaciones, y el script de sincronizacion las borraria.
  const checks = dzVisible().flatMap((t) => [
    ...(t.checks || []).map((ck) => ({
      name: ck.name || "",
      system_named: !ck.name,
      table: califica(t),
      definition: ck.expr || "",
    })),
    ...dzDomChecks(t).map((ck) => ({
      name: ck.name,
      system_named: false,
      table: califica(t),
      definition: ck.expr,
    })),
  ]);
  // Vistas, procedimientos, funciones y disparadores van VACIOS porque el
  // disenador no los modela. El comando los deja fuera de la comparacion por
  // eso mismo: si se compararan, los de la base saldrian todos como que sobran.
  return {
    engine_label: "", tables, views: [], procedures: [], functions: [],
    foreign_keys, indexes, checks, triggers: [],
  };
}

/** Compara el modelo con una de las bases del comparador. */
async function compararModeloCon(lado) {
  const cfg = readConfig(lado);
  const quien = cfg.engine === "sqlite" ? cfg.path : cfg.database;
  if (!quien) { alert(t("dz.readNoConn")); return; }
  if (!dzVisible().length) { alert(t("dz.cmpEmpty")); return; }
  setDzStatus(t("dz.cmpWait"));
  try {
    const modelo = modeloAEsquema(cfg);
    const result = await invoke("compare_model", { model: modelo, target: cfg, options: compareOptions });
    rememberConn(cfg);
    lastObjects = result.comparison?.objects || [];
    lastScript = result.script || "";
    lastUnits = result.script_units || [];
    unitKeys = new Set(lastUnits.map((u) => unitKey(u.object_type, u.name)));
    deselected = new Set();
    lastDiagramA = result.diagram_a || { tables: [], relations: [] };
    lastDiagramB = result.diagram_b || { tables: [], relations: [] };
    lastDiagramDiff = result.diagram_diff || { tables: [], relations: [] };
    renderResults();
    updateScriptFromSelection();
    // Comparar FILAS de un modelo no quiere decir nada: un modelo no tiene
    // filas. La pestania se esconde en vez de ensenarla vacia.
    dzPestanaDatos(false);
    // Dentro de un area se compara SOLO esa area, porque `dzVisible` es lo que
    // se esta mirando. Es util —desplegar un trozo del modelo— pero tiene que
    // verse, o uno creeria haber comparado el modelo entero.
    const area = design.area ? " \u00b7 " + design.area : "";
    document.getElementById("phase-dbs").textContent = t("dz.cmpModel") + area + "  \u21c4  " + dbLabel(cfg);
    hasCompared = true;
    document.querySelector('.step[data-step="comparison"]').disabled = false;
    await showDesigner(false);
    goToStep("comparison");
  } catch (e) {
    alert(t("dz.cmpFail") + "\n\n" + (e?.message || e));
    renderStatus();
  }
}

/** Ensena o esconde la pestania de datos, y saca de ella si estaba puesta. */
function dzPestanaDatos(on) {
  const boton = document.querySelector('.tab[data-tab="data"]');
  if (boton) boton.hidden = !on;
  if (!on && boton && boton.classList.contains("active")) {
    const otra = document.querySelector('.tab[data-tab="objects"]') || document.querySelector(".tab:not([hidden])");
    if (otra) otra.click();
  }
}

function dzConnDesc(lado) {
  let c;
  try { c = readConfig(lado); } catch { return ""; }
  const quien = c.engine === "sqlite" ? (c.path || "").split(/[\\/]/).pop() : c.database;
  return quien ? engineLabel(c.engine) + " \u00b7 " + quien : "";
}

/** Trae el esquema de una de las conexiones del comparador. */
async function leerDeLaBase(lado) {
  const cfg = readConfig(lado);
  const quien = cfg.engine === "sqlite" ? cfg.path : cfg.database;
  if (!quien) { alert(t("dz.readNoConn")); return; }
  if (design.tables.length) {
    let ok = false;
    try { ok = await askConfirm(t("dz.readConfirm").replace("{t}", quien)); } catch { ok = false; }
    if (!ok) return;
  }
  const antes = t("dz.readWait");
  setDzStatus(antes);
  try {
    const sch = await invoke("read_schema", { config: cfg });
    // El dialecto pasa a ser el de la base que se acaba de leer: seguir con el
    // de antes marcaria como desconocido cada tipo que es perfectamente valido.
    await applyDialect(cfg.engine);
    dzSoltarSeleccion();
    design = esquemaAModelo(sch);
    saveDesign();
    renderDesigner();
    // Lo que llega de una base no trae posiciones: sin colocarlo, las tablas
    // caerian todas en la esquina, una encima de otra.
    dzAutoLayout();
    dzZoomAjustar();
    document.getElementById("design-output").hidden = true;
  } catch (e) {
    alert(t("dz.readFail") + "\n\n" + (e?.message || e));
    renderStatus();
  }
}

/** Un aviso pasajero en la barra de estado, sin tocar lo que dice al pintar. */
function setDzStatus(texto) {
  const el = document.getElementById("dz-status");
  if (el) el.textContent = texto;
}

async function cargarEjemplo(ej) {
  if (design.tables.length) {
    let ok = false;
    try { ok = await askConfirm(t("dz.ejLoad")); } catch { ok = false; }
    if (!ok) return;
  }
  dzSoltarSeleccion();
  design = ejConstruir(ej);
  saveDesign();
  renderDesigner();
  document.getElementById("design-output").hidden = true;
}

document.getElementById("auto-layout").addEventListener("click", dzAutoLayout);
document.getElementById("dz-zoom-in").addEventListener("click", () => dzZoomPaso(1.25));
document.getElementById("dz-zoom-out").addEventListener("click", () => dzZoomPaso(0.8));
document.getElementById("dz-zoom-pct").addEventListener("click", () => dzSetZoom(1));
document.getElementById("dz-zoom-fit").addEventListener("click", dzZoomAjustar);
document.getElementById("dz-zoom-max").addEventListener("click", () => dzPantallaCompleta());
// Esc sale de la pantalla completa. Es lo que hace el diagrama del comparador y
// lo que espera cualquiera, sobre todo cuando la barra de menus no esta.
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && document.body.classList.contains("dz-max")) {
    e.preventDefault();
    dzPantallaCompleta(false);
  }
});

dzMenu(document.getElementById("export-menu"), () => {
  const vacio = !design.tables.length;
  return [
    { label: t("dz.exportSql"), hint: vacio ? t("dz.emptyNoModel") : t("dz.exportSqlHint"), off: vacio,
      run: () => showDesignOutput(t("dz.sqlTitle"), designToSql(design.dialect)) },
    { label: t("dz.exportPrisma"), hint: vacio ? t("dz.emptyNoModel") : t("dz.exportPrismaHint"), off: vacio,
      run: () => showDesignOutput(t("dz.prismaTitle"), designToPrisma()) },
  ];
});

/** Ensena u oculta el panel del modelo. */
function dzTogglePanel() {
  const aside = document.querySelector(".dz-tree");
  const grip = document.getElementById("dz-tree-grip");
  if (!aside) return;
  const seVe = !aside.hidden;
  aside.hidden = seVe;
  if (grip) grip.hidden = seVe;
  drawDesignEdges();
}

/** Las opciones de un `select` de la barra, como submenu.
 *
 *  Se leen del propio desplegable en vez de rehacer la lista aqui: el motor y
 *  la version los llena quien sabe de eso, y copiar esa logica en el menu seria
 *  tener dos sitios donde equivocarse. */
function dzSubDeSelect(id) {
  const sel = document.getElementById(id);
  if (!sel) return [];
  return [...sel.options].map((o) => ({
    label: o.textContent, on: o.value === sel.value,
    run: () => { sel.value = o.value; sel.dispatchEvent(new Event("change")); },
  }));
}

/** Coloca las tablas solas, en capas, con dagre.
 *
 *  Se MIDEN las tarjetas que ya estan pintadas en vez de fiarse del tamano
 *  guardado: lo alta que es una tabla depende de cuantas columnas se esten
 *  ensenando, y eso cambia entre la vista logica y la fisica. Colocar con el
 *  alto de la otra vista deja el diagrama con huecos o con solapes.
 *
 *  Solo se mueve lo que se esta VIENDO. Dentro de un area, `setTblPos` guarda
 *  la posicion en el area y no en el modelo, asi que organizar «Ventas» no
 *  descoloca «Almacen»: cada area tiene su propia disposicion y es para lo que
 *  estan. */
function dzAutoLayout() {
  if (!window.dagre) return;
  const tablas = dzVisible();
  if (tablas.length < 2) return;
  const lienzo = document.getElementById("design-canvas");
  if (!lienzo) return;

  const g = new window.dagre.graphlib.Graph();
  g.setGraph({ rankdir: "TB", nodesep: 56, ranksep: 92, marginx: 28, marginy: 28 });
  g.setDefaultEdgeLabel(() => ({}));
  const puestas = new Set();
  for (const tbl of tablas) {
    const card = lienzo.querySelector('.dz-table[data-id="' + tbl.id + '"]');
    if (!card) continue;
    // `offsetWidth` y no `getBoundingClientRect`: el segundo devuelve pixeles
    // de PANTALLA, que la escala encoge, y dagre colocaria con el tamano del
    // zoom en vez de con el del modelo.
    g.setNode(tbl.id, { width: card.offsetWidth, height: card.offsetHeight });
    puestas.add(tbl.id);
  }
  if (puestas.size < 2) return;
  // Del PADRE a la hija, no al reves: asi la que manda queda arriba y el
  // diagrama se lee en el mismo sentido en que se leen las dependencias.
  for (const rel of dzVisibleRels()) {
    if (puestas.has(rel.toTable) && puestas.has(rel.fromTable)) g.setEdge(rel.toTable, rel.fromTable);
  }
  window.dagre.layout(g);

  for (const tbl of tablas) {
    if (!puestas.has(tbl.id)) continue;
    const n = g.node(tbl.id);
    setTblPos(tbl, Math.round(n.x - n.width / 2), Math.round(n.y - n.height / 2));
  }
  saveDesign();
  renderDesigner();
  // El sitio nuevo empieza arriba a la izquierda; si el lienzo se queda donde
  // estaba, uno organiza el modelo y se encuentra mirando un hueco vacio.
  lienzo.scrollTo({ left: 0, top: 0 });
}

// Lo que no se toca mientras se modela vive en la barra de menus; lo que se
// pulsa a cada rato, en la fila de iconos de debajo.
dzMenuBar(document.getElementById("dz-menubar"), [
  { clave: "dz.mbModel", items: () => {
    const vacio = !design.tables.length;
    return [
      { label: t("dz.mNew"), hint: t("dz.mNewHint"), run: modeloNuevo },
      { label: t("dz.openModel"), hint: t("dz.openModelHint"), run: modeloAbrir },
      { label: t("dz.saveModel"), hint: vacio ? t("dz.emptyNoModel") : t("dz.saveModelHint"), off: vacio, run: modeloGuardar },
      null,
      { label: t("dz.examplesPlain"), sub: () =>
        DZ_EJEMPLOS.map((ej) => ({ label: t(ej.clave), hint: t(ej.hint), run: () => cargarEjemplo(ej) })) },
      null,
      { label: t("dz.mNaming"), run: openNamingEditor },
      null,
      { label: t("dz.mImportPrisma"), hint: t("dz.mImportPrismaHint"), run: prismaImportar },
      // Lo que en ERwin es la ingenieria inversa. Las conexiones son las del
      // comparador a proposito: un segundo formulario aqui seria un segundo
      // sitio donde escribir la contrasena.
      { label: t("dz.mRead"), hint: t("dz.mReadHint"), sub: () => ["a", "b"].map((lado) => {
        const quien = dzConnDesc(lado);
        return {
          label: t(lado === "a" ? "dz.mReadA" : "dz.mReadB"),
          hint: quien || t("dz.mReadEmpty"),
          off: !quien,
          run: () => leerDeLaBase(lado),
        };
      }) },
    ];
  } },
  { clave: "dz.mbEdit", items: () => [
    { label: t("dz.mUndo"), hint: t("dz.mUndoHint"), off: !dzPuedeDeshacer(), run: dzDeshacer },
    { label: t("dz.mRedo"), hint: t("dz.mRedoHint"), off: !dzPuedeRehacer(), run: dzRehacer },
    null,
    { label: t("dz.mSelAll"), hint: t("dz.mSelAllHint"), off: dzVisible().length < 1, run: dzMarcarTodas },
    null,
    { label: t("dz.mCopy"), hint: t("dz.mCopyHint"), off: !dzTablasMarcadas().length, run: dzCopiar },
    { label: t("dz.mPaste"), hint: t("dz.mPasteHint"), off: !dzPortaLeer(), run: dzPegar },
    null,
    { label: t("dz.mAlign"), hint: dzTablasMarcadas().length < 2 ? t("dz.mAlignHint") : "",
      off: dzTablasMarcadas().length < 2, sub: () => [
      { label: t("dz.alLeft"), run: () => dzAlinear("izq") },
      { label: t("dz.alCenterV"), run: () => dzAlinear("cenv") },
      { label: t("dz.alRight"), run: () => dzAlinear("der") },
      null,
      { label: t("dz.alTop"), run: () => dzAlinear("arr") },
      { label: t("dz.alCenterH"), run: () => dzAlinear("cenh") },
      { label: t("dz.alBottom"), run: () => dzAlinear("aba") },
      null,
      { label: t("dz.alDistH"), off: dzTablasMarcadas().length < 3, run: () => dzRepartir("h") },
      { label: t("dz.alDistV"), off: dzTablasMarcadas().length < 3, run: () => dzRepartir("v") },
    ] },
  ] },
  { clave: "dz.mbInsert", items: () => [
    { label: t("dz.tipTable"), run: nuevaTabla },
    { label: t("dz.tipSchema"), off: !dz?.supports_schemas, run: nuevoEsquema },
    null,
    { label: t("dz.mRelation"), sub: () => [
      { label: t("dz.mIdent"), on: dzTool === "ident", run: () => dzSetTool("ident") },
      { label: t("dz.mNoIdent"), on: dzTool === "noident", run: () => dzSetTool("noident") },
      { label: t("dz.mM2M"), on: dzTool === "m2m", run: () => dzSetTool("m2m") },
    ] },
    null,
    { label: t("dz.domainNew"), run: () => openDomainEditor(null) },
    { label: t("dz.areaNew"), run: () => openAreaEditor(null) },
  ] },
  { clave: "dz.mbView", items: () => [
    { label: t("dz.viewLogical"), on: dzLogical(), run: () => setView("logical") },
    { label: t("dz.viewPhysical"), on: !dzLogical(), run: () => setView("physical") },
    null,
    { label: t("dz.mPanel"), on: !document.querySelector(".dz-tree")?.hidden, run: dzTogglePanel },
    null,
    { label: t("dz.mLayout"), hint: t("dz.mLayoutHint"), off: dzVisible().length < 2, run: dzAutoLayout },
    null,
    { label: t("dz.mFull"), hint: t("dz.mFullHint"), on: document.body.classList.contains("dz-max"),
      run: () => dzPantallaCompleta() },
    { label: t("dz.mMap"), hint: t("dz.mMapHint"), on: !document.getElementById("dz-map")?.hidden,
      run: () => document.getElementById("dz-map-btn").click() },
    null,
    { label: t("dz.mZoom"), hint: Math.round(dzZoom * 100) + "%", sub: () => [
      { label: t("dz.mZoomIn"), hint: "Ctrl +", off: dzZoom >= DZ_ZOOM_MAX, run: () => dzZoomPaso(1.25) },
      { label: t("dz.mZoomOut"), hint: "Ctrl \u2212", off: dzZoom <= DZ_ZOOM_MIN, run: () => dzZoomPaso(0.8) },
      null,
      { label: t("dz.mZoom100"), hint: "Ctrl 0", on: dzZoom === 1, run: () => dzSetZoom(1) },
      { label: t("dz.mZoomFit"), hint: t("dz.mZoomFitHint"), off: dzVisible().length < 1, run: dzZoomAjustar },
    ] },
    { label: t("dz.mDetail"), sub: () => [
      { label: t("dz.mDetAll"), hint: t("dz.mDetAllHint"), on: dzDetalle === "todo", run: () => dzSetDetalle("todo") },
      { label: t("dz.mDetKeys"), hint: t("dz.mDetKeysHint"), on: dzDetalle === "claves", run: () => dzSetDetalle("claves") },
      { label: t("dz.mDetName"), hint: t("dz.mDetNameHint"), on: dzDetalle === "nombre", run: () => dzSetDetalle("nombre") },
    ] },
  ] },
  { clave: "dz.mbDb", items: () => {
    const vacio = !design.tables.length;
    return [
      { label: t("dz.dialect"), sub: () => dzSubDeSelect("design-dialect") },
      { label: t("dz.version"), sub: () => dzSubDeSelect("design-version") },
      null,
      { label: t("dz.mCmp"), hint: vacio ? t("dz.emptyNoModel") : t("dz.mCmpHint"), off: vacio, sub: () => [
        { label: t("dz.mReadA"), hint: dzConnDesc("a") || t("dz.mReadEmpty"), off: !dzConnDesc("a"), run: () => compararModeloCon("a") },
        { label: t("dz.mReadB"), hint: dzConnDesc("b") || t("dz.mReadEmpty"), off: !dzConnDesc("b"), run: () => compararModeloCon("b") },
      ] },
      null,
      { label: t("dz.exportSql"), hint: vacio ? t("dz.emptyNoModel") : t("dz.exportSqlHint"), off: vacio,
        run: () => showDesignOutput(t("dz.sqlTitle"), designToSql(design.dialect)) },
      { label: t("dz.exportSvg"), hint: vacio ? t("dz.emptyNoModel") : t("dz.exportSvgHint"), off: vacio,
        run: dzExportarDiagrama },
      { label: t("dz.exportInf"), hint: vacio ? t("dz.emptyNoModel") : t("dz.exportInfHint"), off: vacio,
        run: dzExportarInforme },
      { label: t("dz.exportPrisma"), hint: vacio ? t("dz.emptyNoModel") : t("dz.exportPrismaHint"), off: vacio,
        run: () => showDesignOutput(t("dz.prismaTitle"), designToPrisma()) },
    ];
  } },
]);


document.getElementById("copy-design").addEventListener("click", async (e) => {
  const btn = e.currentTarget;
  try {
    await navigator.clipboard.writeText(lastDesignOut);
  } catch {
    const ta = document.createElement("textarea");
    ta.value = lastDesignOut;
    document.body.appendChild(ta);
    ta.select();
    try { document.execCommand("copy"); } catch {}
    ta.remove();
  }
  btn.textContent = t("btn.copied");
  setTimeout(() => (btn.textContent = t("btn.copy")), 1200);
});

document.getElementById("save-design").addEventListener("click", async () => {
  errorBanner.hidden = true;
  const isPrisma = document.getElementById("dz-output-title").textContent === t("dz.prismaTitle");
  try {
    const path = isPrisma
      ? await saveFileDialog(t("dz.save"), "schema.prisma", "Prisma", "prisma")
      : await saveFileDialog(t("dz.save"), "modelo.sql", "SQL", "sql");
    if (path) await invoke("save_text_file", { path, content: lastDesignOut });
  } catch (e) {
    showError(e);
  }
});


// ── Guardar y abrir el modelo en un archivo ──────────────────────────────────
// El modelo vivía solo en localStorage: se va con la caché del navegador
// incrustado, no se comparte y no entra en git. Con un archivo, sí.
//
// El formato es XML y no JSON a propósito: es lo que exportan las herramientas
// de modelado (ERwin entre ellas), se lee a ojo y se diferencia bien en git.
// Las relaciones apuntan a las tablas por NOMBRE —no por el identificador
// interno, que no significa nada fuera del programa— para que el archivo se
// pueda leer y hasta editar a mano.

const MODEL_FORMAT_VERSION = "1";

function xesc(s) {
  return String(s ?? "").replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
}

/** Cómo se nombra una tabla dentro del archivo, para que las relaciones la
 *  encuentren aunque haya dos con el mismo nombre en esquemas distintos. */
function tblKey(tbl) {
  return tbl.schema ? `${tbl.schema}.${tbl.name}` : tbl.name;
}

function designToXml() {
  // Un atributo que no dice nada no se escribe: el archivo queda más corto y
  // se ve de un golpe qué tiene valor puesto a mano.
  const at = (k, v) => (v === "" || v === undefined || v === null ? "" : ` ${k}="${xesc(v)}"`);
  let out = '<?xml version="1.0" encoding="UTF-8"?>\n';
  out += `<schemir-model version="${MODEL_FORMAT_VERSION}"${at("dialect", design.dialect)}${at("engine-version", design.version)}>\n`;

  const esquemas = (design.schemas || []).filter(Boolean);
  if (esquemas.length) {
    out += "  <schemas>\n";
    for (const e of esquemas) out += `    <schema${at("name", e)} />\n`;
    out += "  </schemas>\n";
  }

  // Solo si se ha tocado: un modelo al que nadie le puso reglas no gana nada
  // llevando el glosario por defecto escrito dentro.
  if (design.naming) {
    const nm = design.naming;
    out += `  <naming${at("case", nm.case)}${at("max", nm.max || "")}>\n`;
    for (const w of nm.words || []) {
      if (String(w.from || "").trim()) out += `    <word${at("from", w.from)}${at("to", w.to)} />\n`;
    }
    out += "  </naming>\n";
  }

  if ((design.domains || []).length) {
    out += "  <domains>\n";
    for (const d of design.domains) {
      out += `    <domain${at("name", d.name)}${at("type", fullType(d))}${at("auto", d.auto)}${at("default", d.def)} />\n`;
    }
    out += "  </domains>\n";
  }

  out += "  <tables>\n";
  for (const tbl of design.tables) {
    out += `    <table${at("name", tbl.name)}${at("logical", tbl.logical)}${at("schema", tbl.schema)}${at("color", tbl.color)}${at("x", tbl.x)}${at("y", tbl.y)}${at("w", tbl.w)}${at("h", tbl.h)}>\n`;
    // La definicion de la tabla va en un ELEMENTO y no en un atributo: puede
    // llevar saltos de linea, y un atributo de XML los convierte en espacios al
    // leerlo. La de la columna es de una linea y sigue cabiendo en su atributo.
    if (String(tbl.note || "").trim()) out += `      <note>${xesc(tbl.note.trim())}</note>\n`;
    for (const c of tbl.columns) {
      out += `      <column${at("name", c.name)}${at("logical", c.logical)}${at("domain", c.domain)}${at("type", fullType(c))}${at("auto", c.auto)}${at("default", c.def)}${at("calc", c.calc)}${at("note", c.note)}${c.pk ? ' pk="true"' : ""}${c.nn ? ' nn="true"' : ""} />\n`;
    }
    for (const ix of tblIndexes(tbl)) {
      if (!ix.cols.length) continue;
      // Las columnas en un atributo y separadas por comas: el orden es lo unico
      // que hay que conservar y asi se lee de un vistazo cual manda.
      out += `      <index${at("name", ix.name)}${ix.unique ? ' unique="true"' : ""}${at("columns", ix.cols.join(","))} />\n`;
    }
    for (const k of tblChecks(tbl)) {
      // Sin condicion no hay comprobacion: la fila a medio escribir se queda en
      // la pantalla, no en el archivo.
      if (!String(k.expr || "").trim()) continue;
      out += `      <check${at("name", k.name)}${at("expr", k.expr)} />\n`;
    }
    out += "    </table>\n";
  }
  out += "  </tables>\n";

  // Las areas, despues de las tablas, y apuntando a ellas por su nombre
  // calificado como hacen las relaciones: un id de sesion no significa nada
  // fuera de esta ventana. La posicion propia solo se escribe si la hay.
  const areas = (design.areas || []).filter((a) => a.name);
  if (areas.length) {
    out += "  <areas>\n";
    for (const a of areas) {
      out += `    <area${at("name", a.name)}>\n`;
      for (const id of a.tables) {
        const tbl = dzTableById(id);
        if (!tbl) continue;
        const p = a.pos[id];
        out += `      <member${at("table", tblKey(tbl))}${p ? at("x", p.x) + at("y", p.y) : ""} />\n`;
      }
      out += "    </area>\n";
    }
    out += "  </areas>\n";
  }

  const rels = design.relations.filter((r) => dzTableById(r.fromTable) && dzTableById(r.toTable));
  if (rels.length) {
    out += "  <relations>\n";
    for (const r of rels) {
      const ft = dzTableById(r.fromTable);
      const tt = dzTableById(r.toTable);
      // Una relación de una sola columna se graba como siempre, en atributos,
      // para que los modelos ya guardados y los que se guarden ahora sean el
      // mismo archivo. Las compuestas llevan dentro un <pair> por columna.
      const uno = r.cols.length === 1 ? r.cols[0] : null;
      out +=
        `    <relation${at("name", r.name)}` +
        `${at("child-table", tblKey(ft))}${uno ? at("child-column", uno.from) : ""}` +
        `${at("parent-table", tblKey(tt))}${uno ? at("parent-column", uno.to) : ""}` +
        `${at("verb", r.verb)}${at("verb-inv", r.verbInv)}${at("on-delete", r.onDelete)}${at("on-update", r.onUpdate)}`;
      if (uno) out += " />\n";
      else {
        out += ">\n";
        for (const p of r.cols) {
          out += `      <pair${at("child-column", p.from)}${at("parent-column", p.to)} />\n`;
        }
        out += "    </relation>\n";
      }
    }
    out += "  </relations>\n";
  }

  out += "</schemir-model>\n";
  return out;
}

/** Lee un modelo de XML. Lanza con un mensaje entendible si el archivo no es
 *  uno de estos. */
function xmlToDesign(texto) {
  const doc = new DOMParser().parseFromString(String(texto || ""), "application/xml");
  if (doc.querySelector("parsererror")) throw new Error(t("dz.badXml"));
  const root = doc.documentElement;
  if (!root || root.nodeName !== "schemir-model") throw new Error(t("dz.notModel"));

  const d = {
    tables: [],
    relations: [],
    schemas: [],
    domains: [],
    areas: [],
    area: "",
    naming: null,
    seq: 1,
    dialect: root.getAttribute("dialect") || DZ_DIALECT_DEFAULT,
    version: root.getAttribute("engine-version") || "",
  };

  for (const e of root.querySelectorAll("schemas > schema")) {
    const n = e.getAttribute("name");
    if (n && !d.schemas.includes(n)) d.schemas.push(n);
  }

  const ne = root.querySelector("naming");
  if (ne) {
    d.naming = {
      case: ne.getAttribute("case") || "snake",
      max: Number(ne.getAttribute("max")) || 0,
      words: [...ne.querySelectorAll("word")]
        .map((we) => ({ from: we.getAttribute("from") || "", to: we.getAttribute("to") || "" }))
        .filter((w) => w.from),
    };
  }

  const porNombre = new Map();
  for (const de of root.querySelectorAll("domains > domain")) {
    const nombre = de.getAttribute("name") || "";
    if (!nombre) continue;
    const p = splitType(de.getAttribute("type") || "");
    d.domains.push({
      name: nombre, type: p.type, a: p.a, b: p.b,
      auto: de.getAttribute("auto") || "",
      def: de.getAttribute("default") || "",
    });
  }

  for (const te of root.querySelectorAll("tables > table")) {
    const tbl = {
      id: "t" + d.seq++,
      name: te.getAttribute("name") || "tabla",
      logical: te.getAttribute("logical") || "",
      schema: te.getAttribute("schema") || "",
      color: te.getAttribute("color") || "",
      x: Number(te.getAttribute("x")) || 20,
      y: Number(te.getAttribute("y")) || 20,
      w: Number(te.getAttribute("w")) || 0,
      h: Number(te.getAttribute("h")) || 0,
      columns: [],
      indexes: [],
      checks: [],
      // Solo el <note> propio de esta tabla, no el de ninguna de dentro.
      note: ([...te.children].find((x) => x.tagName === "note") || {}).textContent || "",
    };
    for (const ce of te.querySelectorAll("column")) {
      const p = splitType(ce.getAttribute("type") || "");
      tbl.columns.push({
        name: ce.getAttribute("name") || "columna",
        logical: ce.getAttribute("logical") || "",
        domain: ce.getAttribute("domain") || "",
        type: p.type,
        a: p.a,
        b: p.b,
        auto: ce.getAttribute("auto") || "",
        def: ce.getAttribute("default") || "",
        note: ce.getAttribute("note") || "",
        pk: ce.getAttribute("pk") === "true",
        nn: ce.getAttribute("nn") === "true",
      });
    }
    for (const ie of te.querySelectorAll("index")) {
      const cols = (ie.getAttribute("columns") || "").split(",").map((x) => x.trim()).filter(Boolean);
      if (!cols.length) continue;
      tbl.indexes.push({
        name: ie.getAttribute("name") || "",
        unique: ie.getAttribute("unique") === "true",
        cols,
      });
    }
    for (const ke of te.querySelectorAll("check")) {
      const expr = ke.getAttribute("expr") || "";
      if (!expr.trim()) continue;
      tbl.checks.push({ name: ke.getAttribute("name") || "", expr });
    }
    d.tables.push(tbl);
    porNombre.set(tblKey(tbl), tbl.id);
  }
  if (!d.tables.length) throw new Error(t("dz.emptyModel"));

  for (const ae of root.querySelectorAll("areas > area")) {
    const nombre = ae.getAttribute("name") || "";
    if (!nombre) continue;
    const area = { name: nombre, tables: [], pos: {} };
    for (const me of ae.querySelectorAll("member")) {
      const id = porNombre.get(me.getAttribute("table") || "");
      if (!id || area.tables.includes(id)) continue;
      area.tables.push(id);
      const x = me.getAttribute("x");
      const y = me.getAttribute("y");
      if (x !== null && y !== null) area.pos[id] = { x: Number(x) || 0, y: Number(y) || 0 };
    }
    d.areas.push(area);
  }

  for (const re of root.querySelectorAll("relations > relation")) {
    const from = porNombre.get(re.getAttribute("child-table") || "");
    const to = porNombre.get(re.getAttribute("parent-table") || "");
    // Una relación que apunta a una tabla que no está en el archivo se
    // descarta: mejor abrir el modelo sin ella que no abrirlo.
    if (!from || !to) continue;
    const cols = [...re.querySelectorAll("pair")]
      .map((pe) => ({
        from: pe.getAttribute("child-column") || "",
        to: pe.getAttribute("parent-column") || "",
      }))
      .filter((p) => p.from && p.to);
    // Sin <pair> es una relación de una columna, en atributos: así se graban y
    // así venían los archivos de antes de las claves compuestas.
    if (!cols.length) {
      cols.push({
        from: re.getAttribute("child-column") || "",
        to: re.getAttribute("parent-column") || "",
      });
    }
    d.relations.push({
      id: "r" + d.seq++,
      name: re.getAttribute("name") || "",
      fromTable: from,
      toTable: to,
      cols,
      verb: re.getAttribute("verb") || "",
      verbInv: re.getAttribute("verb-inv") || "",
      onDelete: re.getAttribute("on-delete") || "",
      onUpdate: re.getAttribute("on-update") || "",
    });
  }

  return migrateDesign(d);
}

async function modeloGuardar() {
  errorBanner.hidden = true;
  if (!design.tables.length) return;
  try {
    const path = await saveFileDialog(t("dz.saveModel"), "modelo.schemir.xml", "Schemir", "xml");
    if (path) await invoke("save_text_file", { path, content: designToXml() });
  } catch (e) {
    showError(e);
  }
}

/** Trae un `schema.prisma` como modelo.
 *
 *  Calcada de `modeloAbrir` a proposito: abrir un modelo y traer uno de fuera
 *  son la misma operacion para quien la usa, y el aviso de que se pierde lo que
 *  hay abierto tiene que salir igual en las dos. */
async function prismaImportar() {
  errorBanner.hidden = true;
  try {
    const path = await pickFile(t("dz.mImportPrisma"), [
      { name: "Prisma", extensions: ["prisma"] },
      { name: "*", extensions: ["*"] },
    ]);
    if (!path) return;
    const texto = await invoke("read_text_file", { path });

    // El motor que declare el archivo manda: resolver los tipos contra el que
    // hubiera puesto marcaria como desconocido cada tipo que es correcto.
    const motor = prismaProveedor(texto);
    const antes = design.dialect;
    if (motor && motor !== antes) await applyDialect(motor);

    let salida;
    try {
      // Se lee ANTES de preguntar: si el archivo no sirve, no tiene sentido
      // avisar de que se va a perder el modelo que hay abierto.
      salida = prismaAModelo(texto);
    } catch (e) {
      // Y si no sirve, se deja el motor como estaba: nadie pidio cambiarlo.
      if (motor && motor !== antes) await applyDialect(antes);
      throw e;
    }
    if (design.tables.length) {
      let ok = false;
      try { ok = await askConfirm(t("dz.openConfirm")); } catch { ok = false; }
      if (!ok) {
        if (motor && motor !== antes) await applyDialect(antes);
        return;
      }
    }
    dzSoltarSeleccion();
    design = salida.d;
    saveDesign();
    await applyDialect(design.dialect);
    // Un esquema de Prisma no trae posiciones: sin colocarlo, las tablas
    // caerian todas en la esquina, una encima de otra.
    dzAutoLayout();
    dzZoomAjustar();
    document.getElementById("design-output").hidden = true;
    prismaResumen(salida.avisos);
  } catch (e) {
    alert(t("dz.piFail") + "\n\n" + (e?.message || e));
  }
}

/** Lo que se supuso y lo que no se pudo traer, dicho entero y de una vez.
 *
 *  No es un adorno: es la mitad util del importador. Prisma guarda menos que el
 *  modelo, asi que importar SIEMPRE supone algo, y la regla del proyecto es que
 *  lo que no se puede expresar se dice, nunca se cambia a la callada. */
function prismaResumen(avisos) {
  const cuenta = t("dz.piSummary")
    .replace("{n}", String(design.tables.length))
    .replace("{r}", String(design.relations.length));
  if (!avisos.length) {
    alert(`${t("dz.piTitle")}\n\n${cuenta}\n${t("dz.piClean")}`);
    return;
  }
  // Repetidos fuera: un esquema de cincuenta tablas sin longitudes daria
  // cincuenta veces el mismo aviso y nadie lo leeria.
  const unicos = [...new Set(avisos)];
  alert(`${t("dz.piTitle")}\n\n${cuenta}\n\n${t("dz.piHeading")}\n\n• ${unicos.join("\n• ")}`);
}

async function modeloAbrir() {
  errorBanner.hidden = true;
  try {
    const path = await pickFile(t("dz.openModel"), [
      { name: "Schemir", extensions: ["xml"] },
      { name: "*", extensions: ["*"] },
    ]);
    if (!path) return;
    const texto = await invoke("read_text_file", { path });
    // Se lee ANTES de preguntar: si el archivo no sirve, no tiene sentido
    // avisar de que se va a perder el modelo que hay abierto.
    const cargado = xmlToDesign(texto);
    if (design.tables.length) {
      let ok = false;
      try { ok = await askConfirm(t("dz.openConfirm")); } catch { ok = false; }
      if (!ok) return;
    }
    dzSoltarSeleccion();
    design = cargado;
    saveDesign();
    await applyDialect(design.dialect || DZ_DIALECT_DEFAULT);
  } catch (e) {
    showError(e);
  }
}

// ===========================================================================
// Render de resultados
// ===========================================================================
function renderResults() {
  renderFilters();
  renderRows();
}

// Las cuatro tarjetas grandes decían exactamente lo mismo que estos cuatro
// chips, ciento treinta píxeles más arriba: los mismos cuatro nombres y los
// mismos cuatro números. Con el número dentro del chip se dice una vez, y
// además se puede pulsar, que es justo lo que uno quiere hacer al leerlo:
// «ciento cuarenta y dos diferentes» y clic para quedarse solo con esas.
function renderFilters() {
  const counts = { only_in_left: 0, only_in_right: 0, different: 0, equal: 0 };
  for (const o of lastObjects) counts[o.status]++;
  const el = document.getElementById("filters");
  el.innerHTML = Object.entries(STATUS)
    .map(([k]) => `<button type="button" class="chip ${activeFilters.has(k) ? "" : "off"}" data-k="${k}"><span class="dot"></span><b class="chip-n">${counts[k]}</b>${esc(t("status." + k))}</button>`)
    .join("");
  el.querySelectorAll(".chip").forEach((chip) => {
    chip.addEventListener("click", () => {
      const k = chip.dataset.k;
      activeFilters.has(k) ? activeFilters.delete(k) : activeFilters.add(k);
      chip.classList.toggle("off");
      renderRows();
    });
  });
}

document.getElementById("search").addEventListener("input", (e) => {
  searchText = e.target.value.toLowerCase();
  renderRows();
});

// El orden de los grupos. Primero la tabla, que es de lo que cuelga todo lo
// demas, y detras sus partes en el orden en que se leen al mirar una tabla.
// Alfabetico seria mas facil de escribir y pondria «clave ajena» antes que
// «tabla», que es justo al reves de como se piensa en un esquema.
const ORDEN_TIPO = ["table", "view", "procedure", "function", "trigger", "primary_key",
  "foreign_key", "unique", "index", "check", "sequence", "user_type", "grant"];

// Cuantas filas se aguantan abiertas de golpe. Por encima, los grupos salen
// plegados: con quinientos objetos, una lista abierta es una barra de
// desplazamiento de kilometro y medio y no se encuentra nada.
const DZ_ABIERTO_HASTA = 40;

// Lo que el usuario ha plegado o desplegado A MANO. Solo eso: asi un cambio de
// filtro no le deshace lo que acaba de abrir, pero los grupos que no ha tocado
// siguen la regla de arriba.
const grupoAbierto = new Map();

function renderRows() {
  const container = document.getElementById("rows");
  const needle = searchText;
  const visible = lastObjects.filter(
    (o) => activeFilters.has(o.status) && (needle === "" || o.name.toLowerCase().includes(needle) || typeLabel(o.object_type).toLowerCase().includes(needle))
  );

  container.innerHTML = "";

  // Por tipo, respetando el orden de `visible` dentro de cada grupo.
  const grupos = new Map();
  for (const o of visible) {
    const k = typeKey(o.object_type);
    if (!grupos.has(k)) grupos.set(k, []);
    grupos.get(k).push(o);
  }
  const claves = [...grupos.keys()].sort((a, b) => {
    const ia = ORDEN_TIPO.indexOf(a);
    const ib = ORDEN_TIPO.indexOf(b);
    return (ia < 0 ? 99 : ia) - (ib < 0 ? 99 : ib) || a.localeCompare(b);
  });

  for (const k of claves) {
    const losDelTipo = grupos.get(k);
    // Buscando se abre todo: si el que busca tuviera que desplegar a mano para
    // ver si hay resultado, la busqueda pareceria no encontrar nada.
    const porDefecto = needle !== "" || visible.length <= DZ_ABIERTO_HASTA;
    const abierto = grupoAbierto.has(k) ? grupoAbierto.get(k) : porDefecto;

    const gr = document.createElement("div");
    gr.className = "rows-g" + (abierto ? " open" : "");
    const cab = document.createElement("button");
    cab.type = "button";
    cab.className = "rows-g-head";
    // El desglose por estado en la propia cabecera: plegado, es lo unico que
    // se ve, y «42 tablas» sin decir cuantas cambian no dice nada.
    const porEstado = Object.keys(STATUS)
      .map((e) => [e, losDelTipo.filter((o) => o.status === e).length])
      .filter(([, n]) => n > 0)
      .map(([e, n]) => `<span class="rows-g-n ${STATUS[e].badge}"><span class="dot"></span>${n}</span>`)
      .join("");
    cab.innerHTML =
      `<span class="chev">${abierto ? "\u25be" : "\u25b8"}</span>` +
      `<span class="otype">${objIcon(losDelTipo[0].object_type)}</span>` +
      `<span class="rows-g-t">${esc(typeLabel(losDelTipo[0].object_type))}</span>` +
      `<span class="rows-g-c">${losDelTipo.length}</span>` +
      `<span class="spacer"></span>` +
      porEstado;
    const cuerpo = document.createElement("div");
    cuerpo.className = "rows-g-body";
    cuerpo.hidden = !abierto;
    cab.addEventListener("click", () => {
      const ahora = cuerpo.hidden;
      cuerpo.hidden = !ahora;
      gr.classList.toggle("open", ahora);
      cab.querySelector(".chev").textContent = ahora ? "\u25be" : "\u25b8";
      grupoAbierto.set(k, ahora);
    });
    gr.append(cab, cuerpo);
    container.appendChild(gr);

  for (const o of losDelTipo) {
    const m = STATUS[o.status];
    const hasDetails = o.details && o.details.length > 0;
    const uKey = unitKey(o.object_type, o.name);
    const hasUnit = unitKeys.has(uKey);

    const row = document.createElement("div");
    row.className = "row" + (hasDetails ? " expandable" : "");
    row.dataset.status = o.status;
    const checkHtml = hasUnit
      ? `<input type="checkbox" class="row-check" ${deselected.has(uKey) ? "" : "checked"} title="${esc(t("sel.include"))}" />`
      : `<span class="row-check-spacer" aria-hidden="true"></span>`;
    row.innerHTML =
      `<div class="row-main">` +
      checkHtml +
      `<span class="otype">${objIcon(o.object_type)}</span>` +
      `<span class="oname">${esc(o.name)}</span>` +
      `<span class="ometa">${esc(typeLabel(o.object_type))}</span>` +
      `<span class="spacer"></span>` +
      `<span class="badge ${m.badge}"><span class="dot"></span>${esc(t("status." + o.status))}</span>` +
      `<span class="chev">${hasDetails ? "▸" : ""}</span>` +
      `</div>`;
    if (hasUnit) {
      const cb = row.querySelector(".row-check");
      cb.addEventListener("click", (ev) => ev.stopPropagation());
      cb.addEventListener("change", () => {
        if (cb.checked) deselected.delete(uKey);
        else deselected.add(uKey);
        updateScriptFromSelection();
      });
    }

    if (hasDetails) {
      const det = document.createElement("div");
      det.className = "row-detail";
      det.hidden = true;
      det.innerHTML = detailHtml(o.details);
      row.appendChild(det);
      row.querySelector(".row-main").addEventListener("click", () => {
        det.hidden = !det.hidden;
        row.classList.toggle("open", !det.hidden);
        row.querySelector(".chev").textContent = det.hidden ? "▸" : "▾";
      });
    }
    cuerpo.appendChild(row);
  }
  }
  document.getElementById("empty").hidden = visible.length > 0;
}

function detailHtml(details) {
  const body = details
    .map((d) => `<div class="d-field">${esc(d.field)}</div><div class="d-a">${esc(d.left ?? "—")}</div><div class="d-b">${esc(d.right ?? "—")}</div>`)
    .join("");
  return `<div class="detail-grid"><div class="d-head d-field">${esc(t("detail.field"))}</div><div class="d-head d-a">${esc(t("detail.a"))}</div><div class="d-head d-b">${esc(t("detail.b"))}</div>${body}</div>`;
}

// ===========================================================================
// Resaltado SQL
// ===========================================================================
const SQL_KW = /\b(CREATE|OR|ALTER|DROP|ADD|COLUMN|TABLE|VIEW|PROCEDURE|FUNCTION|TRIGGER|INDEX|CONSTRAINT|PRIMARY|FOREIGN|KEY|REFERENCES|NOT|NULL|DEFAULT|IF|EXISTS|AS|GO|BEGIN|END|SELECT|FROM|WHERE|JOIN|ON|INTO|VALUES|SET|UNIQUE|CHECK)\b/gi;

function highlightSql(sql) {
  return sql
    .split("\n")
    .map((line) => {
      if (line.trimStart().startsWith("--")) return `<span class="sql-c">${esc(line)}</span>`;
      let h = esc(line);
      h = h.replace(/'[^']*'/g, (m) => `<span class="sql-s">${m}</span>`);
      h = h.replace(SQL_KW, (m) => `<span class="sql-k">${m}</span>`);
      return h;
    })
    .join("\n");
}

// ===========================================================================
// Utilidades
// ===========================================================================
function esc(s) {
  return String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
}
function errText(e) {
  if (typeof e === "string") return e;
  return e?.message || JSON.stringify(e);
}

// ===========================================================================
// Toggle de idioma + arranque
// ===========================================================================
document.querySelectorAll(".lang-toggle button").forEach((b) => {
  b.addEventListener("click", () => {
    lang = b.dataset.lang;
    try { localStorage.setItem("schemir.lang", lang); } catch {}
    applyI18n();
  });
});

// Tema: claro / oscuro / sistema (recordado en localStorage).
let theme = (() => {
  try { return localStorage.getItem("schemir.theme") || "system"; } catch { return "system"; }
})();
function applyTheme() {
  document.documentElement.dataset.theme = theme;
  document.querySelectorAll(".theme-toggle button").forEach((b) => b.classList.toggle("active", b.dataset.themeSet === theme));
}
document.querySelectorAll(".theme-toggle button").forEach((b) => {
  b.addEventListener("click", () => {
    theme = b.dataset.themeSet;
    try { localStorage.setItem("schemir.theme", theme); } catch {}
    applyTheme();
  });
});
applyTheme();

if (!window.__TAURI__?.core?.invoke) {
  document.getElementById("no-backend").hidden = false;
}

setupOptions();
applyI18n();

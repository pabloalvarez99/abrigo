# terreno

Un programa para saber la forma del terreno (cerros, valles, alturas) usando
mapas de altura públicos y gratuitos del programa europeo Copernicus.

No es una aplicación para el teléfono: es una pieza que usan otras herramientas,
por ejemplo para calcular hacia dónde se va el humo o el agua.

**Qué tan confiable es.** La lectura de los archivos se comprueba contra otro
programa muy usado (GDAL). Las alturas incluyen techos y copas de árboles, así
que no son la altura exacta del suelo.

**Qué no hace.** No da consejos ni alertas. En una emergencia, siga a SENAPRED
(<https://senapred.cl>) y a los organismos oficiales.

Las alturas vienen de Copernicus DEM y tienen su propia licencia: ver
[DATA.md](DATA.md). El código es libre (MIT). Versión técnica:
[README.md](README.md).

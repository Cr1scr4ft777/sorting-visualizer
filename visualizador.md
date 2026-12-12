# Visualizador de algoritmos de ordenamiento

## 1. Descripción

Desarrollar una aplicación visual interactiva utilizando **Rust** y
**Bevy** para representar el funcionamiento de distintos algoritmos de
ordenamiento.

Cada elemento del arreglo se mostrará como una barra cuya altura
representa su valor. Durante la ejecución, la aplicación visualizará
comparaciones, intercambios y movimientos de elementos.

El proyecto también permitirá registrar estadísticas de las operaciones
realizadas. El objetivo es distinguir claramente entre el costo
algorítmico y el tiempo empleado en representar la animación.

## 2. Objetivos

-   Implementar varios algoritmos de ordenamiento en Rust.
-   Representar gráficamente un arreglo y sus cambios.
-   Controlar la ejecución paso a paso o de forma continua.
-   Comparar algoritmos utilizando el mismo arreglo inicial.
-   Registrar comparaciones, intercambios y escrituras.
-   Comprender cómo separar la lógica del algoritmo de la visualización.

## 3. Algoritmos incluidos

  Algoritmo                     Mejor caso     Promedio    Peor caso
  ---------------- ----------------------- ------------ ------------
  Bubble Sort        O(n) con optimización        O(n²)        O(n²)
  Insertion Sort                      O(n)        O(n²)        O(n²)
  Selection Sort                     O(n²)        O(n²)        O(n²)
  Merge Sort                    O(n log n)   O(n log n)   O(n log n)
  Quick Sort                    O(n log n)   O(n log n)        O(n²)
  Heap Sort                     O(n log n)   O(n log n)   O(n log n)

Las complejidades dependen de la variante e implementación concreta. Por
ejemplo, Bubble Sort alcanza O(n) en el mejor caso si termina
anticipadamente cuando no hubo intercambios en una pasada. Quick Sort
puede alcanzar O(n²) con particiones muy desequilibradas.

## 4. Funcionalidades

### Etapa 1: Representación del arreglo

-   Crear una colección de valores.
-   Dibujar una barra por cada elemento.
-   Escalar la altura de las barras según sus valores.
-   Generar arreglos aleatorios.
-   Permitir elegir la cantidad de elementos.

**Criterio de aceptación:** la aplicación representa correctamente un
arreglo y permite generar otro.

### Etapa 2: Implementación de algoritmos

-   Implementar Bubble Sort.
-   Implementar Insertion Sort.
-   Implementar Selection Sort.
-   Separar cada algoritmo de la lógica gráfica.
-   Comprobar que todos producen un arreglo ordenado.

**Criterio de aceptación:** cada algoritmo ordena correctamente
distintos arreglos, incluidos arreglos vacíos, de un elemento, ordenados
e invertidos.

### Etapa 3: Animación

-   Mostrar los índices o elementos que se están comparando.
-   Resaltar los elementos que intercambian posiciones.
-   Representar los desplazamientos de elementos.
-   Permitir modificar la velocidad.
-   Permitir pausar, reanudar y reiniciar la animación.

**Criterio de aceptación:** la animación representa las operaciones del
algoritmo sin alterar incorrectamente el resultado.

### Etapa 4: Estadísticas

Mostrar, como mínimo:

-   Comparaciones.
-   Intercambios.
-   Escrituras o asignaciones en el arreglo.
-   Cantidad de elementos.
-   Estado de la ejecución.

**Criterio de aceptación:** los contadores reflejan las operaciones
registradas por la implementación.

### Etapa 5: Comparación simultánea

-   Crear dos o más copias del mismo arreglo inicial.
-   Ejecutar algoritmos diferentes sobre cada copia.
-   Mostrar sus resultados en paneles separados.
-   Mantener estadísticas independientes.
-   Permitir reiniciar la comparación con los mismos datos.

**Criterio de aceptación:** todos los algoritmos comparados reciben
exactamente la misma entrada inicial.

### Etapa 6: Generación de casos

Permitir generar diferentes distribuciones:

-   Aleatorio.
-   Ordenado de menor a mayor.
-   Ordenado de mayor a menor.
-   Casi ordenado.
-   Valores repetidos.

**Criterio de aceptación:** el usuario puede seleccionar una
distribución y observar cómo afecta el comportamiento de los algoritmos.
# Política de privacidad — PocketPharma

*Versión 1.0 — 30 de noviembre de 2026*

## 1. Quiénes somos
PocketPharma (la «aplicación») está publicada por **BarracudApps**, Bélgica (número de empresa BE0786897157; domicilio social: Rue de la Station 290, 5621 Morialmé, Bélgica). Contacto: barracudapps@gmail.com.

## 2. Principio esencial: sus datos permanecen en su dispositivo
Todos los datos que usted introduce en la aplicación, incluidos los datos relativos a la salud (categoría especial de datos, artículo 9 del RGPD), se almacenan **únicamente en su dispositivo**, en un archivo cifrado. **El editor nunca recibe, ve ni trata estos datos.** No disponemos de ningún servidor con sus datos ni de medio alguno para leerlos.

## 3. Qué guarda la aplicación en su dispositivo
- su botiquín (nombres, principios activos, dosis, cantidades, fechas de caducidad, números de lote, códigos de barras, notas, fotos de los envases);
- los miembros del hogar que usted cree (nombre o etiqueta, fecha de nacimiento, peso, condiciones declaradas que utiliza el asistente de automedicación);
- tratamientos, recetas, recordatorios e historial de tomas;
- los datos de contacto de sus profesionales sanitarios;
- los ajustes de la aplicación (idioma, umbrales de alerta, bloqueo).

En la versión web (PWA instalable), estos datos se conservan en el almacenamiento IndexedDB de su navegador, en su dispositivo.

## 4. Lo que no hacemos
- ninguna cuenta ni registro;
- ninguna herramienta de analítica, estadística de uso ni servicio de informes de fallos;
- ninguna publicidad ni SDK publicitario;
- ninguna cookie, rastreo, huella digital ni rastreador de terceros;
- ninguna venta ni cesión de datos. No disponemos de datos que vender o ceder.

## 5. Servicios en línea opcionales
La aplicación funciona totalmente sin conexión. Solo las funciones siguientes se conectan a Internet, y únicamente cuando usted las utiliza. Antes de la primera consulta en línea del mapa y antes de la primera búsqueda de una foto oficial del envase, la aplicación solicita su consentimiento.
- **Servidores de teselas de OpenStreetMap** (visualización del mapa): reciben su dirección IP y la zona del mapa mostrada (solicitudes de teselas).
- **API Overpass** (farmacias, hospitales, médicos, etc. cercanos): recibe las coordenadas de la zona buscada.
- **Nominatim** (búsqueda de direcciones): recibe la dirección o el lugar que usted escribe.
- **Fotos oficiales de envases AEMPS – CIMA (España, opcional)**: para envases españoles (código de barras 847000…), puede obtener la foto oficial de la caja. Solo tras su consentimiento (se pide la primera vez, revocable en Ajustes > Servicios en línea), la aplicación envía el código nacional español de 6 dígitos (CN) del producto, además de su dirección IP inherente a cualquier solicitud HTTPS, a cima.aemps.es (AEMPS, autoridad pública española, dentro de la UE). La imagen se guarda cifrada en su cofre con el crédito «AEMPS – CIMA». No se envía nada más y el editor no recibe nada. Sin consentimiento se muestra una ilustración integrada de la forma farmacéutica (sin red).
- **Open Food Facts (códigos de barras desconocidos, opcional)**: para un código de barras escaneado que no figura en ningún catálogo (por ejemplo, un complemento alimenticio) puede buscar el producto en línea. Solo tras su consentimiento (solicitado la primera vez, retirable en Ajustes > Servicios en línea), la aplicación envía el número del código de barras, junto con su dirección IP inherente a toda petición HTTPS, a Open Food Facts, Open Products Facts u Open Beauty Facts (world.openfoodfacts.org y sitios hermanos; asociación sin ánimo de lucro, servidores en Francia). El nombre, la marca y la cantidad devueltos (datos ODbL) rellenan el formulario con la nota «Open Food Facts (ODbL)». No se envía nada más y el editor no recibe nada.
- **GitHub Releases** (solo versiones de escritorio, comprobación de actualizaciones): recibe su dirección IP y la versión instalada. Las actualizaciones están firmadas criptográficamente.
- **Versión web**: las páginas se sirven desde GitHub Pages, que recibe su dirección IP cuando usted carga la aplicación, conforme a la declaración de privacidad de GitHub.
- **Google Play** (Android) y **Apple App Store** (iOS) gestionan la instalación y las actualizaciones según sus propias políticas de privacidad. A través de la aplicación no recibimos de ellos ningún dato personal.

Estos servicios son explotados por terceros, que actúan según sus propias políticas de privacidad. Nosotros no recibimos ninguna de estas informaciones. El mapa puede quedar sin usar; el resto de la aplicación no depende de él.

## 6. Funciones de compartición (siempre iniciadas por usted)
No se envía nada salvo que usted inicie una acción de compartición, y usted elige el canal (SMS, correo electrónico, código QR, archivo o copiar y pegar). La aplicación solo genera un código o un archivo; no lo transmite por sí misma.
- **Código anonimizado para un profesional (PPA1)**: contiene medicamentos, cantidades, fechas de caducidad, tratamientos y, por cada persona, una letra anónima («A», «B») con su edad. **Excluye** nombres, notas, números de serie y fotos.
- **Actualización de un profesional (PPU1)**: un código que usted recibe y decide fusionar en su botiquín.
- **Compartición en el hogar (PPH1)**: un código para otra persona de su hogar, que elige cómo fusionarlo. Está pensado para personas de confianza; trátelo como confidencial, porque puede contener más información que el código anonimizado.
- **Copia de seguridad y exportación**: un archivo de copia de seguridad cifrado y una exportación JSON legible, guardados donde usted decida. La exportación legible no está cifrada: consérvela con cuidado.

Quien reciba un código o un archivo suyo pasa a ser responsable de él. Elija un canal seguro (el SMS y el correo electrónico no tienen cifrado de extremo a extremo).

## 6 bis. Apps de salud y archivos FHIR (opcional)
Solo si lo activa en la ficha de una persona (pantalla «Apps de salud»), con un consentimiento distinto para cada sentido, PocketPharma intercambia datos con las apps de salud de su dispositivo. El intercambio se queda en el dispositivo: no se envía nada a ningún servidor y el editor no recibe nada.
- **Lectura** desde Health Connect (Android) o Salud (iOS): peso y estatura (hasta un año de historial) y, si su dispositivo los ofrece, alergias, enfermedades, medicamentos y vacunas de sus registros médicos. Usted ve una vista previa y elige lo que se añade.
- **Escritura** en Health Connect o Salud: solo el peso que usted decida enviar.
- **Archivo FHIR** (formato estándar de historias clínicas): puede exportar la ficha de una persona a un archivo que otras apps pueden leer, o importar un archivo así. El archivo exportado no está cifrado: guárdelo con cuidado.
- Estos datos de salud se tratan sobre la base de su consentimiento explícito (RGPD, art. 9.2.a). Puede retirarlo en cualquier momento en PocketPharma y en los ajustes de Health Connect o Salud; los datos ya importados permanecen en su caja fuerte hasta que los elimine. Los datos obtenidos mediante Health Connect solo se usan para las funciones aquí descritas y nunca se venden ni se usan para publicidad.

## 7. Transferencia a otro dispositivo
El archivo de transferencia cifrado (PPT1) está protegido por un código de un solo uso. Cuando el nuevo dispositivo confirma la transferencia con un código de 6 dígitos introducido en el dispositivo antiguo, **el dispositivo antiguo se borra por completo**. Por tanto, sus datos existen en un único dispositivo.

## 8. Permisos y motivos
- **Cámara**: escanear códigos de barras, códigos QR y GS1 DataMatrix; fotografiar el envase. Las imágenes permanecen en el dispositivo.
- **Notificaciones**: mostrar recordatorios de tomas y alertas.
- **Alarmas exactas** (Android): activar los recordatorios a la hora indicada. Sin este permiso, los recordatorios pueden retrasarse.
- **Ubicación** (aproximada o precisa, solo mientras la aplicación está abierta): centrar el mapa en usted y encontrar servicios cercanos. Opcional; puede escribir una dirección.
- **Archivos**: usted elige los archivos con el selector del sistema para importar o guardar copias de seguridad; la aplicación no solicita acceso a todos sus archivos.

Puede denegar o retirar cualquier permiso en los ajustes del dispositivo; las funciones afectadas quedarán limitadas.

## 9. Conservación
Los datos permanecen en su dispositivo hasta que usted los elimine o desinstale la aplicación. El historial de tomas se depura automáticamente a los 400 días. La función «Borrar todo» de la aplicación elimina inmediatamente todos los datos, tras una doble confirmación. En Android, la copia de seguridad en la nube está desactivada para la aplicación (allowBackup=false): nada sale del dispositivo mediante las copias de seguridad del sistema.

## 10. Sus derechos
El acceso, la portabilidad y la supresión están disponibles directamente en la aplicación: exportación JSON legible (artículo 20 del RGPD) y «Borrar todo» (artículo 17 del RGPD); puede rectificar sus datos en cualquier momento. Dado que no conservamos ningún dato sobre usted, las solicitudes dirigidas a nosotros solo pueden referirse a nuestra propia correspondencia (por ejemplo, los correos electrónicos que nos envíe). Puede escribir a barracudapps@gmail.com.

Los profesionales que utilicen el perfil profesional siguen siendo responsables, como responsables del tratamiento, de los datos de sus pacientes (incluidos información, base jurídica y conservación).

## 11. Menores
Los miembros del hogar pueden ser menores. Sus datos permanecen en el dispositivo del padre, la madre o el tutor, bajo la responsabilidad de ese adulto. La aplicación **no está dirigida a menores de 16 años como usuarios**; no recopilamos a sabiendas datos de menores.

## 12. Seguridad
- cifrado en reposo con **Argon2id** (derivación de clave) y **XChaCha20-Poly1305**;
- bloqueo opcional de la aplicación con PIN de 6 dígitos o contraseña de al menos 10 caracteres, bloqueo automático tras inactividad y retrasos crecientes tras 5 intentos fallidos;
- **un PIN o una contraseña olvidados no pueden recuperarse**: sus datos quedarían ilegibles. Haga copias de seguridad.

## 13. Autoridad de control
Puede presentar una reclamación ante la Autoridad belga de Protección de Datos (Autorité de protection des données / Gegevensbeschermingsautoriteit, www.dataprotectionauthority.be) o ante la autoridad de su país de residencia (en España, la Agencia Española de Protección de Datos).

## 14. Cambios
Podemos actualizar esta política, por ejemplo cuando cambie una función. La versión y la fecha figuran al principio. Los cambios relevantes se indicarán en las notas de la versión.

## 15. Contacto
BarracudApps, Bélgica — barracudapps@gmail.com

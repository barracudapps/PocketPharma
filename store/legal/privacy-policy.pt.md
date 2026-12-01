# Política de privacidade — PocketPharma

*Versão 1.0 — 30 de novembro de 2026*

## 1. Quem somos
A PocketPharma (a «aplicação») é publicada pela **BarracudApps**, Bélgica (número de empresa BE0786897157; sede: Rue de la Station 290, 5621 Morialmé, Bélgica). Contacto: barracudapps@gmail.com.

## 2. Princípio essencial: os seus dados ficam no seu dispositivo
Todos os dados que introduz na aplicação, incluindo os dados relativos à saúde (categoria especial de dados, artigo 9.º do RGPD), são armazenados **exclusivamente no seu dispositivo**, num ficheiro cifrado. **O editor nunca recebe, vê ou trata estes dados.** Não temos qualquer servidor com os seus dados nem forma de os ler.

## 3. O que a aplicação guarda no seu dispositivo
- a sua farmácia caseira (nomes, substâncias ativas, dosagens, quantidades, prazos de validade, números de lote, códigos de barras, notas, fotografias das embalagens);
- os membros do agregado familiar que criar (nome próprio ou designação, data de nascimento, peso, condições declaradas utilizadas pelo auxiliar de automedicação);
- tratamentos, prescrições, lembretes e histórico de tomas;
- os contactos dos seus profissionais de saúde;
- as definições da aplicação (idioma, limiares de alerta, bloqueio).

Na versão web (PWA instalável), estes dados são guardados no armazenamento IndexedDB do seu navegador, no seu dispositivo.

## 4. O que não fazemos
- sem conta nem registo;
- sem ferramentas de análise, estatísticas de utilização ou serviços de relatório de falhas;
- sem publicidade e sem SDK publicitário;
- sem cookies, rastreio, impressão digital do dispositivo ou rastreadores de terceiros;
- sem venda nem partilha de dados. Não dispomos de quaisquer dados para vender ou partilhar.

## 5. Serviços em linha facultativos
A aplicação funciona totalmente sem ligação à Internet. Apenas as funcionalidades seguintes contactam a Internet, e só quando as utiliza. Antes da primeira consulta em linha do mapa e antes da primeira consulta de uma fotografia oficial da embalagem, a aplicação pede o seu consentimento.
- **Servidores de mosaicos do OpenStreetMap** (apresentação do mapa): recebem o seu endereço IP e a área do mapa visualizada (pedidos de mosaicos).
- **API Overpass** (farmácias, hospitais, médicos, etc. nas proximidades): recebe as coordenadas da área pesquisada.
- **Nominatim** (pesquisa de moradas): recebe a morada ou o local que escreve.
- **Fotografias oficiais das embalagens AEMPS – CIMA (Espanha, opcional)**: para embalagens espanholas (código de barras 847000…), pode obter a fotografia oficial da caixa. Só após o seu consentimento (pedido da primeira vez, revogável em Definições > Serviços online), a aplicação envia o código nacional espanhol de 6 dígitos (CN) do produto, mais o seu endereço IP inerente a qualquer pedido HTTPS, para cima.aemps.es (AEMPS, autoridade pública espanhola, dentro da UE). A imagem é guardada cifrada no seu cofre com o crédito «AEMPS – CIMA». Nada mais é enviado e o editor não recebe nada. Sem consentimento, é mostrada uma ilustração integrada da forma farmacêutica (sem rede).
- **Open Food Facts (códigos de barras desconhecidos, opcional)**: para um código de barras lido que não consta de nenhum catálogo (por exemplo, um suplemento alimentar) pode procurar o produto online. Apenas após o seu consentimento (pedido da primeira vez, revogável em Definições > Serviços online), a aplicação envia o número do código de barras, juntamente com o seu endereço IP inerente a qualquer pedido HTTPS, ao Open Food Facts, Open Products Facts ou Open Beauty Facts (world.openfoodfacts.org e sites irmãos; associação sem fins lucrativos, servidores em França). O nome, a marca e a quantidade devolvidos (dados ODbL) preenchem o formulário com a nota «Open Food Facts (ODbL)». Nada mais é enviado e o editor não recebe nada.
- **GitHub Releases** (apenas versões para computador, verificação de atualizações): recebe o seu endereço IP e a versão instalada. As atualizações são assinadas criptograficamente.
- **Versão web**: as páginas são servidas pelo GitHub Pages, que recebe o seu endereço IP quando carrega a aplicação, nos termos da declaração de privacidade do GitHub.
- **Google Play** (Android) e **Apple App Store** (iOS) tratam da instalação e das atualizações segundo as suas próprias políticas de privacidade. Não recebemos deles, através da aplicação, quaisquer dados pessoais.

Estes serviços são explorados por terceiros, que atuam segundo as suas próprias políticas de privacidade. Não recebemos nenhuma destas informações. O mapa pode permanecer por utilizar; o resto da aplicação não depende dele.

## 6. Funcionalidades de partilha (sempre iniciadas por si)
Nada é enviado sem que inicie uma ação de partilha, e o canal (SMS, e-mail, código QR, ficheiro ou copiar e colar) é escolhido por si. A aplicação apenas produz um código ou um ficheiro; não o transmite por si própria.
- **Código anonimizado para um profissional (PPA1)**: contém medicamentos, quantidades, prazos de validade, tratamentos e, para cada pessoa, uma letra anónima («A», «B») com a idade. **Exclui** nomes, notas, números de série e fotografias.
- **Atualização de um profissional (PPU1)**: um código que recebe e decide integrar na sua farmácia caseira.
- **Partilha no agregado familiar (PPH1)**: um código para outra pessoa do seu agregado, que escolhe como o integrar. Destina-se a pessoas de confiança; trate-o como confidencial, porque pode conter mais do que o código anonimizado.
- **Cópia de segurança e exportação**: um ficheiro de cópia de segurança cifrado e uma exportação JSON legível, guardados onde decidir. A exportação legível não é cifrada: guarde-a com cuidado.

Quem receber um código ou ficheiro seu passa a ser responsável por ele. Escolha um canal seguro (o SMS e o e-mail não têm cifragem de ponta a ponta).

## 6-A. Apps de saúde e ficheiros FHIR (facultativo)
Apenas se o ativar na ficha de uma pessoa (ecrã «Aplicações de saúde»), com um consentimento distinto para cada sentido, a PocketPharma troca dados com as apps de saúde do seu dispositivo. A troca fica no dispositivo: nada é enviado para um servidor e o editor não recebe nada.
- **Leitura** a partir do Health Connect (Android) ou Saúde (iOS): peso e altura (até um ano de histórico) e, se o dispositivo os disponibilizar, alergias, doenças, medicamentos e vacinas dos seus registos médicos. Vê uma pré-visualização e escolhe o que é adicionado.
- **Escrita** no Health Connect ou Saúde: apenas o peso que decidir enviar.
- **Ficheiro FHIR** (formato padrão dos registos de doentes): pode exportar a ficha de uma pessoa para um ficheiro legível por outras apps, ou importar um ficheiro desses. O ficheiro exportado não está cifrado: guarde-o com cuidado.
- Estes dados de saúde são tratados com base no seu consentimento explícito (RGPD, art. 9.º, n.º 2, al. a)). Pode retirá-lo a qualquer momento na PocketPharma e nas definições do Health Connect ou Saúde; os dados já importados ficam no seu cofre até os eliminar. Os dados obtidos através do Health Connect são usados apenas para as funções aqui descritas e nunca são vendidos nem usados para publicidade.

## 7. Transferência para outro dispositivo
O ficheiro de transferência cifrado (PPT1) é protegido por um código de utilização única. Quando o novo dispositivo confirma a transferência com um código de 6 dígitos introduzido no dispositivo antigo, **o dispositivo antigo é totalmente apagado**. Os seus dados existem, assim, num único dispositivo.

## 8. Permissões e motivos
- **Câmara**: ler códigos de barras, códigos QR e GS1 DataMatrix; fotografar a embalagem. As imagens ficam no dispositivo.
- **Notificações**: mostrar lembretes de tomas e alertas.
- **Alarmes exatos** (Android): disparar os lembretes à hora pedida. Sem esta permissão, os lembretes podem atrasar-se.
- **Localização** (aproximada ou precisa, apenas com a aplicação aberta): centrar o mapa na sua posição e encontrar serviços próximos. Facultativa; pode escrever uma morada.
- **Ficheiros**: os ficheiros são escolhidos através do seletor do sistema para importar ou guardar cópias de segurança; a aplicação não pede acesso a todos os seus ficheiros.

Pode recusar ou retirar qualquer permissão nas definições do dispositivo; as funcionalidades em causa ficarão limitadas.

## 9. Conservação
Os dados ficam no seu dispositivo até os eliminar ou desinstalar a aplicação. O histórico de tomas é eliminado automaticamente após 400 dias. A função «Apagar tudo» da aplicação elimina imediatamente todos os dados, após dupla confirmação. No Android, a cópia de segurança na nuvem está desativada para a aplicação (allowBackup=false): nada sai do dispositivo através das cópias de segurança do sistema.

## 10. Os seus direitos
O acesso, a portabilidade e o apagamento estão disponíveis diretamente na aplicação: exportação JSON legível (artigo 20.º do RGPD) e «Apagar tudo» (artigo 17.º do RGPD); pode retificar os dados a qualquer momento. Como não detemos dados a seu respeito, os pedidos dirigidos a nós só podem dizer respeito à nossa própria correspondência (por exemplo, os e-mails que nos enviar). Pode escrever para barracudapps@gmail.com.

Os profissionais que utilizam o perfil profissional continuam a ser responsáveis, enquanto responsáveis pelo tratamento, pelos dados dos seus doentes (incluindo informação, fundamento de licitude e conservação).

## 11. Crianças
Os membros do agregado familiar podem ser crianças. Os seus dados permanecem no dispositivo do pai, mãe ou tutor, sob a responsabilidade desse adulto. A aplicação **não se destina a crianças com menos de 16 anos como utilizadores**; não recolhemos intencionalmente dados de crianças.

## 12. Segurança
- cifragem em repouso com **Argon2id** (derivação de chave) e **XChaCha20-Poly1305**;
- bloqueio facultativo da aplicação com PIN de 6 dígitos ou palavra-passe de, pelo menos, 10 caracteres, bloqueio automático após inatividade e atrasos crescentes após 5 tentativas falhadas;
- **um PIN ou uma palavra-passe esquecidos não podem ser recuperados**: os seus dados ficariam ilegíveis. Faça cópias de segurança.

## 13. Autoridade de controlo
Pode apresentar reclamação à Autoridade belga de Proteção de Dados (Autorité de protection des données / Gegevensbeschermingsautoriteit, www.dataprotectionauthority.be) ou à autoridade do seu país de residência (em Portugal, a Comissão Nacional de Proteção de Dados).

## 14. Alterações
Podemos atualizar esta política, por exemplo quando uma funcionalidade muda. A versão e a data constam no início. As alterações relevantes serão referidas nas notas de versão.

## 15. Contacto
BarracudApps, Bélgica — barracudapps@gmail.com

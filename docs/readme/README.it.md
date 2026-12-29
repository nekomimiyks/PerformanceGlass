# Performance Glass – Monitor prestazioni PC

[日本語](../../README.md) · [English](README.en.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [한국어](README.ko.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português](README.pt.md) · **Italiano** · [Русский](README.ru.md) · [Bahasa Indonesia](README.id.md)

Monitor delle prestazioni leggero per Windows 10 e 11 (x64). Un unico grafico mostra attività di CPU, memoria, disco, Ethernet, Wi-Fi e GPU, con aggiornamenti circa ogni secondo.

Scegli un intervallo di 1, 10 o 60 minuti, oppure di 6 o 12 ore. Consulta frequenza della CPU, memoria usata, letture e scritture su disco, traffico di rete, memoria GPU dedicata e temperature disponibili. L’app segue scala, tema e lingua di Windows. La lingua si può anche scegliere manualmente.

Dal menu contestuale puoi mostrare l’icona solo nell’area di notifica mantenendo visibile il grafico. L’impostazione resta attiva dopo il riavvio.

Da “Informazioni sull’app” puoi valutare l’app in Microsoft Store e richiedere funzionalità o segnalare bug su GitHub.

0.1.28 — Il nome dell’app indica la funzione nella tua lingua. La versione GitHub crea un collegamento sul desktop solo alla prima installazione.

## Scarica

Avvia l’ultima versione di `PerformanceGlass-v*-Windows-x64-Setup.exe`. Al termine, scegli **Sì** per avviare l’app o **No** per uscire. Con lo stesso account Windows, le impostazioni della versione ZIP vengono conservate. Il programma di installazione di GitHub non è firmato.

[GitHub Releases](https://github.com/nekomimiyks/PerformanceGlass/releases/latest) · [Microsoft Store](https://apps.microsoft.com/detail/9PJ34ZZHSD01)

La versione GitHub crea un collegamento sul desktop solo alla prima installazione. Nella versione GitHub puoi attivare il controllo automatico degli aggiornamenti dal menu contestuale. Per impostazione predefinita è disattivato. Scegli **Aggiorna** per scaricare, verificare e avviare il programma di installazione.

La temperatura della CPU appare quando le autorizzazioni correnti consentono di leggere un provider WMI locale compatibile in esecuzione. L’assistente della temperatura nella versione GitHub è disattivato per impostazione predefinita. L’app propone di installare PawnIO o di richiedere diritti di amministratore solo dopo l’attivazione manuale.

## Screenshot

Gli screenshot mostrano dati di esempio.

### Normale (Scuro)

![Normale (Scuro)](../images/it/normal.png)

### Normale (Chiaro)

![Normale (Chiaro)](../images/it/normal-light.png)

### Solo grafico (Scuro)

![Solo grafico (Scuro)](../images/it/graph-only.png)

### Solo grafico (Chiaro)

![Solo grafico (Chiaro)](../images/it/graph-only-light.png)

## Backup e ripristino delle impostazioni

Fai clic con il tasto destro e scegli **Salva backup delle impostazioni** per salvare un file `.pgbackup`. Scegli **Ripristina impostazioni**, apri il file e conferma per applicare le preferenze di visualizzazione. Il backup esclude la cronologia delle misurazioni, l’avvio con Windows e le scelte sui diritti di amministratore.

## Comandi

- Fai doppio clic sul grafico o premi `F11` per mostrare o nascondere la cornice mantenendo dimensioni e posizione del grafico.
- Trascina un bordo o un angolo per ridimensionare la finestra. La modalità solo grafico può scendere a 280 × 60 pixel fisici.
- Passa il puntatore sul grafico per vedere i valori. Usa il tasto destro o `F10` per impostare cronologia, lingua, grafico della barra delle applicazioni e area di notifica. La modalità nell’area di notifica è disattivata in modo predefinito.

«Informazioni sull’app» nel menu contestuale mostra la versione in uso e i collegamenti alle app dell’editore su GitHub e Microsoft Store.

All’avvio dell’app, anche quando si accede a Windows, il grafico viene visualizzato nella posizione e con le dimensioni salvate.

La versione di Microsoft Store può riavviarsi automaticamente dopo un aggiornamento che la chiude mentre è in esecuzione.

[Informativa sulla privacy (giapponese)](../privacy.md) · [Licenza MIT](../../LICENSE) · [Avvisi di terze parti](../../THIRD_PARTY_NOTICES.txt)

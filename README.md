<div align="center">

<img src="assets/branding/farol-icon-256.png" width="110" alt="Farol">

# Farol — API Verifier

**Será que os teus modelos de AI estão mesmo a funcionar?**

App de desktop para Windows que testa, com a tua chave, se os modelos de AI de um provider
respondem realmente — e avisa-te quando deixam de responder.

</div>

---

## O problema

Tens chaves de API de um ou vários providers de AI. A lista de modelos diz que tens 40, 50, 100 modelos
disponíveis... mas quando tentas usar um, dá erro. Ou está deprecado. Ou a tua chave não tem permissão.
Ou dá rate limit. E não há forma fácil de saber quais é que funcionam **agora**, nem de perceber quando
um deles deixou de funcionar.

Testar à mão, um a um, é preciso e dá vontade de chorar.

## A solução

O **Farol** é como um farol: aponta a luz e mostra quais os modelos que ainda respondem.

É uma aplicação de desktop que, com a tua chave, faz um **teste real** a cada modelo (uma chamada
mínima, não é só ver se o nome aparece na lista) e diz-te, em segundos:

- quais é que estão **OK**;
- quais estão **deprecados**;
- quais dão **rate limit**;
- quais a tua chave **não tem permissão** para usar;
- quais dão **erro do provider**;
- e quanto tempo demora cada um a responder (**latência**).

Tudo o que testares fica guardado no teu PC, por isso podes ver o **histórico**, **comparar** dois
momentos no tempo e receber **alertas** quando algo muda (ex.: um modelo passou de OK a deprecado).

## Como se usa

1. **Escolhe o provider** e cola a tua chave (a chave pode ficar guardada no Windows, em segurança).
2. A app vai buscar a **lista de modelos** desse provider.
3. **Selecionas quais** queres testar — ou todos — e clicas em *Validar selecionados*.
4. Vês o resultado em segundos: um resumo no topo (totais, OK, falhas, rate limit, latência média)
   e uma tabela com o estado de cada modelo.

O teste é feito em paralelo (podes ajustar quantos ao mesmo tempo nas Definições), por isso testar
50 modelos leva uma fração do tempo que levaria à mão.

## O que a app tem

| Página | O que faz |
| --- | --- |
| **Verificar** | O ecrã principal: configura o provider, carrega modelos, valida e mostra os resultados com latência. Exporta para CSV ou JSON. |
| **Histórico** | Todos os testes anteriores guardados, com o detalhe de cada um. |
| **Comparar** | Escolhe dois testes e vê exatamente o que mudou entre eles (modelo a modelo). |
| **Alertas** | A lista das mudanças de estado que a app detetou. |
| **Definições** | Concorrência, timeout, retries, tipo de teste (chat ou embeddings), validação automática agendada, cache, tema (Night/Papel), idioma (PT/EN). |

Extras que fazem a vida mais fácil:

- **Notificações do Windows** quando um modelo muda de estado;
- **Validação automática** de X em X tempo, sem ter de clicar em nada;
- **Tema claro e escuro** e app em **português ou inglês**;
- Fica na bandeja do sistema (system tray) e ocupa pouco.

## Prints da app

**Escolher o provider e começar** — os modelos só carregam depois de introduzir a chave:

![Ecrã inicial: escolha do provider](assets/screenshots/verify-provider.png)

**Verificar — modelos carregados e prontos a validar:**

![Modelos carregados e selecionados](assets/screenshots/verify-models.png)

**Resultados** — resumo no topo, estado e latência de cada modelo, exportação CSV/JSON:

![Resultados da validação](assets/screenshots/verify-results.png)

**Histórico** — todos os testes anteriores:

![Histórico de runs](assets/screenshots/history.png)

**Comparar** — dois testes lado a lado, com o que mudou entre eles:

![Comparação entre runs](assets/screenshots/compare.png)

**Alertas** — as mudanças de estado detetadas:

![Alertas de mudança de estado](assets/screenshots/alerts.png)

**Definições** — probe, rede, agendamento, cache, aparência:

![Definições](assets/screenshots/settings.png)

## Onde ficam os teus dados

Tudo no teu PC, sempre:

- as **chaves** ficam no gestor de credenciais do Windows (nunca em ficheiros, nunca enviadas para fora);
- os **resultados** ficam numa base de dados local (`%APPDATA%\ApiVerifier\data.db`);
- a app funciona **offline** para tudo o que é histórico, comparações e alertas — a internet só é
  usada para falar com os providers.

## Providers suportados

NVIDIA NIM · OpenRouter · OpenAI · Anthropic · Groq · Together AI · Fireworks AI · Ollama (local) ·
LM Studio (local) · e qualquer endpoint **OpenAI-compatível** (basta indicar o base URL e a chave).

## Instalação

A app é distribuída como instalador MSI para Windows (x64), com atalhos no Menu Iniciar e no Desktop.
Nas releases do GitHub está o ficheiro `Farol-<versão>-x86_64.msi` — descarrega, executa, e já está.

## Releases automáticas

O MSI é construído automaticamente pelo GitHub Actions (`.github/workflows/release.yml`) a partir de
cada tag `v*` — corre os testes, gera o instalador e cria uma release draft com o MSI em anexo.

## Build (para quem quiser compilar)

Precisa do [Rust](https://rustup.rs/) estável:

```powershell
cargo build --release
```

O binário fica em `target\release\ApiVerifier.exe`.

Para gerar o MSI localmente:

```powershell
cargo install cargo-wix --locked
choco install wixtoolset --version=3.14.1 -y   # se o WiX 3 não estiver instalado
cargo wix -n Farol
```

O instalador permite instalar **só para o utilizador atual** (sem direitos de administrador) ou
**para todos os utilizadores**. Atualizar por cima de uma versão anterior preserva os dados.

## Desinstalação

Por "Definições → Aplicações" (Aplicações e Funcionalidades) ou:

```powershell
msiexec /x {F90E36FA-7662-4787-8AAB-4A950B82736C}
```

Os dados do utilizador **não são removidos** na desinstalação.

## Licença

Proprietária e restritiva — ver `LICENSE`.

## Nome

**Farol** é o nome de marca e de deploy; os identificadores técnicos (`ApiVerifier.exe`,
`%APPDATA%\ApiVerifier`, keyring) mantêm-se para não quebrar atualizações nem dados. O ícone é um
farol-chave com um feixe em forma de ✓.
# Farol (API Verifier)

App desktop em Rust (egui) que valida se modelos de AI de vários providers estão **realmente funcionando** com a sua chave — não só constando na lista de `/models`.

**Farol** é o nome de marca e de deploy; os identificadores técnicos (`ApiVerifier.exe`, `%APPDATA%\ApiVerifier`, keyring) mantêm-se para não quebrar atualizações nem dados. O ícone é um farol-chave com um feixe em forma de ✓ — a ideia é mostrar quais os modelos que ainda respondem.

## Providers suportados
- NVIDIA NIM
- OpenRouter
- OpenAI
- Anthropic
- Qualquer endpoint OpenAI-compatível (base URL + chave)

## Flow
1. Selecione o provider.
2. Introduza a API key (modelos só carregam depois).
3. Carregar modelos (`GET /models`).
4. Selecione quais testar (checkboxes + "selecionar todos").
5. Validar (probe com `max_tokens: 1`, concorrência configurável).
6. Veja a tabela: modelo | status | latência | erro.
7. Histórico de runs em SQLite + alertas desktop em mudanças de status.
8. Exporte CSV/JSON.

## Build
```powershell
cargo build --release
```
Binário em `target\release\ApiVerifier.exe`.

## Instalação (MSI)
Releases publicam `Farol-<versão>-x86_64.msi` (build reproduzível no GitHub Actions a partir de tags `v*`). Para gerar localmente:

```powershell
cargo install cargo-wix --locked
choco install wixtoolset --version=3.14.1 -y   # se o WiX 3 não estiver instalado
cargo wix -n Farol
```
O MSI fica em `target\wix\Farol-<versão>-x86_64.msi` (o `-n` dá o nome do produto ao ficheiro; sem ele o cargo-wix usa o nome do pacote Cargo, `api_verifier`).

Durante a instalação, o ecrã "Escolha do escopo de instalacao" permite:
- **Apenas para mim** (default): instala em `%LOCALAPPDATA%\Programs\Farol`, sem UAC;
- **Para todos os utilizadores**: instala em `Program Files`, requer direitos de administrador (executar o MSI como administrador).

O instalador cria atalhos no Menu Iniciar e no Desktop, mostra o EULA e regista a aplicação em "Aplicações e Funcionalidades" com ícone. Atualiza por cima de versões anteriores (major upgrade) preservando os dados.

## Desinstalação
Use "Aplicações e Funcionalidades" (Definições → Aplicações) ou:

```powershell
msiexec /x {F90E36FA-7662-4787-8AAB-4A950B82736C}
```

Os dados do utilizador **não são removidos**: `%APPDATA%\ApiVerifier\data.db` e as chaves guardadas no Windows Credential Manager permanecem após a desinstalação.

## Licença
Proprietária e restritiva — ver `LICENSE`. O texto deve ser validado juridicamente antes de qualquer distribuição pública.

## DB
`%APPDATA%\ApiVerifier\data.db`.

## Documentação
A documentação do projeto é mantida localmente num vault Obsidian (fora deste repositório). Consulte o plano e o roadmap no vault para detalhes de implementação.
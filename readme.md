# semaninha. 🎶
[![Build Status](https://drone.envs.net/api/badges/piuvas/semaninha/status.svg)](https://drone.envs.net/piuvas/semaninha)

# instruções de uso

pré-requisitos:

* [cargo](https://doc.rust-lang.org/cargo/).
* [chave last.fm](https://www.last.fm/api).
* [chave listenbrainz](https://listenbrainz.readthedocs.io/en/latest/users/api/index.html).

## compilando.

```sh
cargo build --release
```

## utilizando.

copie o arquivo `sample.env` para `.env` e edite seu conteúdo com suas chaves pública. dependendo do ambiente, você pode colocar as variáveis `LASTFM_API_KEY` e `LISTENBRAINZ_API_KEY` de outra forma.

> [!TIP]
> você também pode utilizar as variáveis opcionais:
> - `PORT` para escolher uma porta de execução local
> - `NO_CLEANUP` para ignorar a limpeza de cache (útil se, por algum motivo, você estiver rodando múltiplas instâncias com um symlink.)

```sh
cp sample.env .env
vim .env
```

faça um diretório para a execução do programa. o sub-diretório `collages/` irá conter o cache baseado no sistema de arquivos.


```sh
mkdir ~/semaninha
mkdir ~/semaninha/collages
cp static ~/semaninha/
```

um exemplo de como executar o programa:

```sh
cp target/release/semaninha ~/semaninha
cd ~/semaninha
./semaninha
```

ao executar o programa, o serviço irá iniciar no endereço `127.0.0.1:1337` e você pode utilizar um proxy reverso para serví-lo na internet.

---

## créditos.

fonte principal: [mona sans](https://github.com/mona-sans).
fonte utilizada nas colagens: [atkinson hyperlegible](https://www.brailleinstitute.org/freefont/).
tema de cores: [rosé pine](https://rosepinetheme.com/).

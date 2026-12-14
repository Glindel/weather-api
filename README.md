# [weather-api](https://roadmap.sh/projects/weather-api-wrapper-service)



API HTTP en Rust qui retourne la météo d'une ville en allant chercher les
données sur l'API tierce [Open-Meteo](https://open-meteo.com/) (gratuite, sans
clé API).

Projet type "Weather API Wrapper Service" (roadmap.sh) : wrapper HTTP avec
cache, gestion d'erreurs propre et rate limiting.

## Stack

- **axum 0.8** + **tokio 1** — serveur HTTP sur le port `3000`
- **reqwest 0.13** (`features = ["json", "query"]`) — client HTTP vers Open-Meteo
- **serde** — (dé)sérialisation JSON
- **moka 0.12** (`feature = "future"`) — cache in-memory, TTL 12 h
- **tower_governor 0.8** — rate limiting

## Lancement

```bash
cargo run
```

Le serveur écoute sur `0.0.0.0:3000`.

## Endpoints

### `GET /health`

Sonde de santé.

```bash
curl http://localhost:3000/health
# -> 200 OK
```

### `GET /weather/{city}`

Retourne la météo (prévisions horaires `temperature_2m`) pour une ville.

```bash
curl http://localhost:3000/weather/Paris
# -> 200 + prévisions (géocodage Open-Meteo puis appel forecast)
```

Codes de retour :

| Code | Cas |
|------|-----|
| `200` | succès (météo retournée, depuis le cache ou Open-Meteo) |
| `404` | ville inconnue (`AppError::UnknownCity`) |
| `429` | rate limit dépassé (trop de requêtes) |
| `502` | API tierce indisponible ou erreur réseau (`AppError::TiersApiDown`) |

Exemples :

```bash
curl http://localhost:3000/weather/zzzzqqq   # -> 404 "This city doesn't exit !"
```

## Comportement interne

- **Géocodage** : `geocoding-api.open-meteo.com/v1/search` avec `count=1`
  (premier résultat), paramètres passés via `.query(...)` (encodage URL
  automatique, gère espaces/accents : "New York", "São Paulo").
- **Météo** : `api.open-meteo.com/v1/forecast` avec `hourly=temperature_2m`.
- **Cache** : `moka::future::Cache<String, Forecast>`, TTL **12 h**.
  Clé = nom de ville normalisé (`trim` + `to_lowercase`), donc `Paris`,
  `paris` et ` Paris ` partagent la même entrée. La 2e requête sur une ville
  en cache ne touche pas Open-Meteo.
- **Rate limiting** : `tower_governor` avec `GlobalKeyExtractor`,
  **2 requêtes/s, burst de 5**, puis `429 Too Many Requests`.

## Structure

```
src/
├── main.rs                  # démarrage du serveur (port 3000)
├── state.rs                 # AppState : reqwest::Client + cache moka
├── error.rs                 # AppError (404/502) + IntoResponse
├── routes/
│   ├── mod.rs               # router + GovernorLayer
│   ├── health.rs            # GET /health
│   └── weather.rs           # GET /weather/{city} (cache + appels Open-Meteo)
└── open_meteo/
    ├── mod.rs               # geocode() + current_weather()
    └── models.rs            # structs serde des réponses Open-Meteo
```

## Tests manuels

```bash
cargo run &

curl http://localhost:3000/health                 # 200 OK
curl http://localhost:3000/weather/Paris           # 200 (appel Open-Meteo)
curl http://localhost:3000/weather/Paris           # 200 (cache, même générationtime_ms)
curl http://localhost:3000/weather/zzzzqqq         # 404
for i in $(seq 1 10); do curl -s -o /dev/null -w "%{http_code}\n" http://localhost:3000/health; done
# -> 200 x5 (burst) puis 429
```

## Améliorations prévues

- Cache **Redis** (partagé entre plusieurs instances) à la place de / en
  complément de moka
- Rate limiting **par IP** (`PeerIpKeyExtractor` + `ConnectInfo`) au lieu d'une
  limite globale
- Traduire le `weather_code` WMO d'Open-Meteo en texte lisible
- Géocodage : `count > 1` et/ou filtre par pays (évite les homonymes, ex.
  "Londres" -> village argentin)

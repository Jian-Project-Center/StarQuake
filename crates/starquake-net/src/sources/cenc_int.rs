//! CENC 烈度速报：NowQuake V2 冷启动 GET `/v2/events` + WebSocket（禁止持续轮询 GET）。

use starquake_config::CencIntSourceConfig;
use starquake_core::{CencIntEvent, CencIntStation, HealthStatus};
use serde_json::Value;
use std::time::Duration;
use tokio::task::JoinHandle;
use tracing::{info, warn};

use crate::bus::{emit_health, NetEvent, NetTx};
use crate::sources::ws::{redact_url, run_ws_loop, WsLoopOpts};
use crate::time_parse::parse_time_str;

pub fn spawn(tx: NetTx, cfg: CencIntSourceConfig) -> Vec<JoinHandle<()>> {
    if !cfg.enabled {
        return Vec::new();
    }
    let http_base = cfg.http_base.trim_end_matches('/').to_string();
    let ws_url = cfg.ws_url.clone();
    let page_size = cfg.list_page_size.clamp(1, 200);
    info!(
        http = %http_base,
        ws = %redact_url(&ws_url),
        page_size,
        "cenc_int: spawn NowQuake V2"
    );

    vec![tokio::spawn(async move {
        let client = match reqwest::Client::builder()
            .user_agent(starquake_util::USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                warn!("cenc_int client: {e}");
                emit_health(&tx, "cenc_int", HealthStatus::Abnormal);
                return;
            }
        };

        emit_health(&tx, "cenc_int", HealthStatus::Fluctuating);
        let list_url = format!("{http_base}/v2/events?offset=0&limit={page_size}");
        match client.get(&list_url).send().await {
            Ok(resp) if resp.status().is_success() => match resp.bytes().await {
                Ok(body) => match parse_event_list(&body) {
                    Ok(list) => {
                        if !list.is_empty() {
                            let _ = tx.send(NetEvent::CencIntList(list.clone()));
                            if let Some(id) = list.first().map(|e| e.eq_id.clone()) {
                                let event_url = format!("{http_base}/v2/events/{id}");
                                match client.get(&event_url).send().await {
                                    Ok(er) if er.status().is_success() => {
                                        match er.bytes().await {
                                            Ok(eb) => match serde_json::from_slice::<Value>(&eb)
                                                .ok()
                                                .and_then(|v| parse_v2_report(&v))
                                            {
                                                Some(ev) => {
                                                    let _ = tx.send(NetEvent::CencInt(ev));
                                                }
                                                None => {
                                                    warn!("cenc_int event parse empty {id}");
                                                }
                                            },
                                            Err(e) => warn!("cenc_int event body: {e}"),
                                        }
                                    }
                                    Ok(er) if er.status().as_u16() == 410 || er.status().as_u16() == 404 => {
                                        warn!(status = %er.status(), id = %id, "cenc_int event missing/revoked");
                                    }
                                    Ok(er) => {
                                        warn!(status = %er.status(), id = %id, "cenc_int event http");
                                    }
                                    Err(e) => warn!("cenc_int event fetch: {e}"),
                                }
                            }
                        }
                        emit_health(&tx, "cenc_int", HealthStatus::Normal);
                    }
                    Err(e) => {
                        warn!("cenc_int list parse: {e}");
                        emit_health(&tx, "cenc_int", HealthStatus::Abnormal);
                    }
                },
                Err(e) => {
                    warn!("cenc_int list body: {e}");
                    emit_health(&tx, "cenc_int", HealthStatus::Abnormal);
                }
            },
            Ok(resp) => {
                warn!(status = %resp.status(), "cenc_int list http");
                emit_health(&tx, "cenc_int", HealthStatus::Abnormal);
            }
            Err(e) => {
                warn!("cenc_int list fetch: {e}");
                emit_health(&tx, "cenc_int", HealthStatus::Abnormal);
            }
        }

        run_ws_loop(
            tx,
            WsLoopOpts {
                source: "cenc_int",
                url: ws_url,
                resolve_url: None,
                on_open_texts: vec![
                    r#"{"type":"ping"}"#.into(),
                    r#"{"type":"query_latest","limit":1}"#.into(),
                ],
                periodic_texts: vec![r#"{"type":"ping"}"#.into()],
                periodic_secs: 45,
                backoff_max_secs: 60,
                // 服务端约 60s 心跳
                stale_secs: 150,
            },
            ingest_cenc_int_frame,
        )
        .await;
    })]
}

pub fn ingest_cenc_int_frame(tx: &NetTx, text: &str) {
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return;
    };
    let schema_type = v
        .get("schema")
        .and_then(|s| s.get("type"))
        .and_then(|x| x.as_str())
        .unwrap_or("");

    match schema_type {
        "cenc-intensity-stream" => {
            // heartbeat / pong
        }
        "cenc-intensity-report" => {
            if let Some(ev) = parse_v2_report(&v) {
                let _ = tx.send(NetEvent::CencInt(ev));
            }
        }
        "cenc-intensity-report-collection" => {
            if let Some(arr) = v.get("data").and_then(|x| x.as_array()) {
                for item in arr {
                    if let Some(ev) = parse_v2_report(item) {
                        let _ = tx.send(NetEvent::CencInt(ev));
                    }
                }
            }
        }
        _ => {
            // StreamError 或未知帧：忽略
        }
    }
}

fn parse_event_list(body: &[u8]) -> Result<Vec<CencIntEvent>, String> {
    let v: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
    let arr = v
        .get("data")
        .and_then(|x| x.as_array())
        .ok_or_else(|| "list data not array".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        if let Some(e) = parse_v2_summary(item) {
            out.push(e);
        }
    }
    Ok(out)
}

fn parse_v2_summary(v: &Value) -> Option<CencIntEvent> {
    let eq_id = v.get("eventId")?.as_str()?.trim().to_string();
    if eq_id.is_empty() {
        return None;
    }
    let happen_time = v
        .get("originTime")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let happen_ms = parse_time_str(&happen_time).unwrap_or(0);
    let lat = opt_f64_req(v, "latitude")?;
    let lon = opt_f64_req(v, "longitude")?;
    Some(CencIntEvent {
        eq_id,
        happen_time,
        update_time: v
            .get("updatedAt")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        hypocenter: v
            .get("epicenter")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .trim()
            .to_string(),
        magnitude: opt_f64(v, "magnitude").unwrap_or(0.0),
        depth_km: opt_f64(v, "depth"),
        latitude: lat,
        longitude: lon,
        max_intensity: opt_f64(v, "maximumIntensity"),
        max_forecast_intensity: opt_f64(v, "maximumForecastIntensity"),
        info: String::new(),
        stations: Vec::new(),
        happen_ms,
        report_number: v
            .get("reportNumber")
            .and_then(|x| x.as_u64())
            .unwrap_or(0) as u32,
    })
}

fn parse_v2_report(v: &Value) -> Option<CencIntEvent> {
    let schema_type = v
        .get("schema")
        .and_then(|s| s.get("type"))
        .and_then(|x| x.as_str())
        .unwrap_or("");
    if !schema_type.is_empty() && schema_type != "cenc-intensity-report" {
        return None;
    }

    let meta = v.get("metadata");
    let identity = meta.and_then(|m| m.get("identity"));
    let timestamps = meta.and_then(|m| m.get("timestamps"));
    let data = v.get("data")?;
    let event = data.get("event")?;
    let report = data.get("report");
    let details = data.get("details");
    let epicenter = event.get("epicenter");

    let eq_id = identity
        .and_then(|i| i.get("eventId"))
        .or_else(|| event.get("eventId"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if eq_id.is_empty() {
        return None;
    }

    let happen_time = event
        .get("originTime")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let happen_ms = parse_time_str(&happen_time).unwrap_or(0);

    let lat = epicenter
        .and_then(|e| opt_f64_req(e, "latitude"))
        .or_else(|| opt_f64_req(event, "latitude"))?;
    let lon = epicenter
        .and_then(|e| opt_f64_req(e, "longitude"))
        .or_else(|| opt_f64_req(event, "longitude"))?;

    let hypocenter = epicenter
        .and_then(|e| e.get("name"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let update_time = timestamps
        .and_then(|t| t.get("updatedAt"))
        .or_else(|| report.and_then(|r| r.get("internalUpdateTime")))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    let report_number = identity
        .and_then(|i| i.get("reportNumber"))
        .or_else(|| report.and_then(|r| r.get("reportNumber")))
        .and_then(|x| x.as_u64())
        .unwrap_or(0) as u32;

    let stations = data
        .get("stations")
        .and_then(|x| x.as_array())
        .map(|arr| arr.iter().filter_map(parse_station).collect::<Vec<_>>())
        .unwrap_or_default();

    let info = details
        .and_then(|d| d.get("info"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();

    Some(CencIntEvent {
        eq_id,
        happen_time,
        update_time,
        hypocenter,
        magnitude: opt_f64(event, "magnitude").unwrap_or(0.0),
        depth_km: opt_f64(event, "depth"),
        latitude: lat,
        longitude: lon,
        max_intensity: details.and_then(|d| opt_f64(d, "maximumIntensity")),
        max_forecast_intensity: details.and_then(|d| opt_f64(d, "maximumForecastIntensity")),
        info,
        stations,
        happen_ms,
        report_number,
    })
}

fn parse_station(v: &Value) -> Option<CencIntStation> {
    let lat = opt_f64_req(v, "latitude")?;
    let lon = opt_f64_req(v, "longitude")?;
    let name = v
        .get("stationid")
        .or_else(|| v.get("name"))
        .or_else(|| v.get("id"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let place = v
        .get("location_name")
        .and_then(|ln| {
            ln.get("placename")
                .or_else(|| ln.get("county"))
                .and_then(|x| x.as_str())
        })
        .or_else(|| v.get("place").and_then(|x| x.as_str()))
        .unwrap_or("")
        .trim()
        .to_string();
    let intensity = opt_f64(v, "int").or_else(|| opt_f64(v, "intensity"));
    Some(CencIntStation {
        name,
        place,
        latitude: lat,
        longitude: lon,
        intensity,
        forecast_int: opt_f64(v, "forecast_int"),
        pga: opt_f64(v, "pga"),
        pgv: opt_f64(v, "pgv"),
    })
}

fn opt_f64(v: &Value, key: &str) -> Option<f64> {
    let x = v.get(key)?;
    if x.is_null() {
        return None;
    }
    let n = if let Some(f) = x.as_f64() {
        f
    } else {
        let s = x.as_str()?;
        s.trim().parse().ok()?
    };
    if n.is_finite() {
        Some(n)
    } else {
        None
    }
}

fn opt_f64_req(v: &Value, key: &str) -> Option<f64> {
    opt_f64(v, key)
}

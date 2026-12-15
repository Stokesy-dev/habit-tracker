use crate::{model::*, today};
use leptos::*;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name=connectTracker)]
    fn connect(url: &str, key: &str, callback: &js_sys::Function);
    #[wasm_bindgen(catch)]
    pub async fn transport(method: &str, args: String) -> Result<JsValue, JsValue>;
}
#[derive(Clone, Copy)]
pub struct Store {
    pub data: RwSignal<Data>,
    pub user: RwSignal<String>,
    pub status: RwSignal<String>,
    pub now: RwSignal<i32>,
    busy: RwSignal<bool>,
    again: RwSignal<bool>,
    queue: RwSignal<Vec<Value>>,
    ready: RwSignal<bool>,
}
fn local() -> web_sys::Storage {
    window().local_storage().unwrap().unwrap()
}
impl Store {
    pub fn new() -> Self {
        let s = Self {
            data: create_rw_signal(Data::default()),
            user: create_rw_signal(String::new()),
            status: create_rw_signal("Connecting…".into()),
            now: create_rw_signal(today()),
            busy: create_rw_signal(false),
            again: create_rw_signal(false),
            queue: create_rw_signal(vec![]),
            ready: create_rw_signal(false),
        };
        let cb = Closure::<dyn Fn(String)>::new(move |id: String| {
            if id != s.user.get_untracked() {
                if !s.user.get_untracked().is_empty() {
                    let _ = local().remove_item(&format!("{}.cache", s.key()));
                }
                s.user.set(id);
                s.data.set(Data::default());
                s.ready.set(false);
                s.queue.set(
                    local()
                        .get_item(&s.key())
                        .ok()
                        .flatten()
                        .and_then(|x| serde_json::from_str(&x).ok())
                        .unwrap_or_default(),
                );
                if let Some(mut cache) = local()
                    .get_item(&format!("{}.cache", s.key()))
                    .ok()
                    .flatten()
                    .and_then(|raw| serde_json::from_str::<Data>(&raw).ok())
                {
                    for op in s.queue.get_untracked() {
                        cache.apply(&op)
                    }
                    s.data.set(cache);
                    s.ready.set(true);
                }
            }
            if s.user.get_untracked().is_empty() {
                if s.status.get_untracked() == "Connecting…" {
                    s.status.set(String::new())
                }
            } else {
                s.refresh()
            }
        });
        let url = option_env!("SUPABASE_URL")
            .filter(|v| !v.is_empty())
            .unwrap_or("https://rwyiggwjnextbhbhkngb.supabase.co");
        let key = option_env!("SUPABASE_PUBLISHABLE_KEY")
            .filter(|v| v.starts_with("sb_publishable_"))
            .unwrap_or("sb_publishable_jkNyjTiGA33lE8eW_0uLzw_lm4_uuBK");
        connect(url, key, cb.as_ref().unchecked_ref());
        cb.forget();
        s
    }
    fn key(self) -> String {
        format!("little.pending.{}", self.user.get_untracked())
    }
    fn persist(self, q: &[Value]) -> bool {
        local().set_item(&self.key(), &json!(q).to_string()).is_ok()
    }
    pub fn write(self, op: Value) {
        let mut q = self.queue.get_untracked();
        q.push(op.clone());
        if !self.persist(&q) {
            self.status.set("Storage full • change rejected".into());
            return;
        }
        self.queue.set(q);
        self.data.update(|a| a.apply(&op));
        self.status.set("Saving…".into());
        self.refresh()
    }
    pub fn refresh(self) {
        if self.now.get_untracked() != today() {
            self.now.set(today());
        }
        if self.busy.get_untracked() {
            self.again.set(true);
            return;
        }
        self.busy.set(true);
        spawn_local(async move {
            loop {
                self.again.set(false);
                let id = self.user.get_untracked();
                if id.is_empty() {
                    break;
                }
                let result = self.flush(&id).await;
                if self.user.get_untracked() != id {
                    continue;
                }
                if result.is_err() {
                    self.status.set(
                        if window().navigator().on_line() {
                            "Sync failed • Retry"
                        } else {
                            "Offline • Retry"
                        }
                        .into(),
                    );
                    break;
                }
                if !self.again.get_untracked() {
                    self.status.set("Synced".into());
                    break;
                }
            }
            self.busy.set(false);
        })
    }
    async fn flush(self, id: &str) -> Result<(), JsValue> {
        if !window().navigator().on_line() {
            return Err(JsValue::NULL);
        }
        while let Some(op) = self.queue.with_untracked(|q| q.first().cloned()) {
            transport("little_write", json!({"owner_id":id,"op":op}).to_string()).await?;
            if self.user.get_untracked() != id {
                return Ok(());
            }
            self.queue.update(|q| {
                q.remove(0);
            });
            self.persist(&self.queue.get_untracked());
        }
        let raw = transport("little_read", "{}".into()).await?;
        if self.user.get_untracked() != id || !self.queue.with_untracked(Vec::is_empty) {
            return Ok(());
        }
        let data: Data = serde_json::from_str(&raw.as_string().unwrap_or_default())
            .map_err(|_| JsValue::NULL)?;
        if data.plans.is_empty() {
            self.write(json!({"day":today(),"kind":"init","plan":Plan::default()}));
        } else {
            let _ = local().set_item(&format!("{}.cache", self.key()), &json!(data).to_string());
            if self.data.with_untracked(|a| a != &data) {
                self.data.set(data);
            }
            if !self.ready.get_untracked() {
                self.ready.set(true)
            }
        }
        Ok(())
    }
    pub fn loaded(self) -> bool {
        self.ready.get()
    }
}

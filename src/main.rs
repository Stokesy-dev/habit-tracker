mod core;
mod model;
mod sync;
use crate::{core::*, model::*, sync::*};
use chrono::{Datelike, Duration, NaiveDate};
use leptos::*;
use serde_json::json;
use wasm_bindgen::JsCast;
fn today() -> i32 {
    ist((js_sys::Date::now() / 1000.) as i64)
}
fn date(d: i32) -> NaiveDate {
    NaiveDate::from_ymd_opt(1970, 1, 1).unwrap() + Duration::days(d.into())
}
fn jan(y: i32) -> i32 {
    (NaiveDate::from_ymd_opt(y, 1, 1).unwrap() - date(0)).num_days() as i32
}
fn main() {
    mount_to_body(app)
}
fn app() -> impl IntoView {
    let s = Store::new();
    let email = create_node_ref::<html::Input>();
    let password = create_node_ref::<html::Input>();
    let auth = move |method: &'static str| {
        let args = json!({"email":email.get().unwrap().value().trim(),"password":password.get().unwrap().value()});
        s.status.set("Connecting…".into());
        spawn_local(async move {
            match transport(method, args.to_string()).await {
                Err(e) => s
                    .status
                    .set(e.as_string().unwrap_or("Connection failed".into())),
                Ok(_) => {
                    if method == "signUp" && s.user.get_untracked().is_empty() {
                        s.status.set("Check your email to confirm.".into())
                    }
                }
            }
        })
    };
    let settings = create_rw_signal(false);
    let detail = create_rw_signal(String::new());
    let selected = create_rw_signal(None::<i32>);
    let year = create_rw_signal(date(today()).year());
    let home = move || {
        settings.set(false);
        detail.set(String::new());
        selected.set(None);
        year.set(date(today()).year())
    };
    let dark = create_rw_signal(
        window()
            .local_storage()
            .unwrap()
            .unwrap()
            .get_item("little.theme")
            .unwrap()
            .map(|v| v == "dark")
            .unwrap_or_else(|| {
                window()
                    .match_media("(prefers-color-scheme: dark)")
                    .ok()
                    .flatten()
                    .map(|m| m.matches())
                    .unwrap_or(false)
            }),
    );
    view! {
        <main class:dark=move||dark.get()><div class="wrap">
        <header><button class="brand" on:click=move |_|home()>"little by little"<em>"."</em></button>
        <nav><button aria-label="Toggle theme" on:click=move |_|{dark.update(|d|*d = !*d);let _=window().local_storage().unwrap().unwrap().set_item("little.theme",if dark.get_untracked(){"dark"}else{"light"});}>{move||if dark.get(){"☀"}else{"☾"}}</button>
        <Show when=move||s.loaded()><button on:click=move |_|{if settings.get_untracked(){home()}else{settings.set(true)}}>{move||if settings.get(){"Done"}else{"Settings"}}</button></Show></nav></header>
        <Show when=move||s.user.get().is_empty()>
        <form on:submit=move|e|{e.prevent_default();auth("signInWithPassword")}>
        <small>"DAILY HABITS"</small><h1>"Welcome back"</h1>
        <label>"Email"<input node_ref=email type="email" autocomplete="email" required/></label>
        <label>"Password"<input node_ref=password type="password" autocomplete="current-password" required/></label>
        <button class="primary">"Sign in"</button><button type="button" on:click=move |_|auth("signUp")>"Create account"</button><p>{move||s.status.get()}</p>
        </form></Show>
        <Show when=move||!s.user.get().is_empty()>
        <button class="status" on:click=move |_|s.refresh()>{move||s.status.get()}</button>
        {move||if !s.loaded(){().into_view()}else if settings.get(){edit(s,home).into_view()}else{
        let a=s.data.get();let now=s.now.get();let day=selected.get().unwrap_or(now);let id=detail.get();
        let start=*a.plans.keys().next().unwrap();
        let stats=a.stats(start,now,&id);
        let (k,n)=a.count(day,"");
        let title=a.plans.values().rev().flat_map(|p|&p.habits).find(|h|h.id==id).map(|h|h.name.clone());
        let mut items=vec![];
        if let Some(plan)=a.plan(day){
        for h in &plan.habits{
        let key=h.id.clone();let name=key.clone();let checked=a.checks.contains(&(day,key.clone()));
        items.push(view!{<div class="row" class:checked=checked>
        <label class="box"><input aria-label=h.name.clone() type="checkbox" prop:checked=checked on:change=move |ev|s.write(json!({"day":day,"habit":key,"done":event_target_checked(&ev)}))/></label>
        <button class="name" on:click=move |_|detail.set(name.clone())>{h.name.clone()}</button><span>{h.target.clone()}</span></div>});
        }}
        let week=a.stats(now-date(now).weekday().num_days_from_monday() as i32,now,"");
        let month=a.stats(now-date(now).day0() as i32,now,"");
        let individual=title.is_some();
        let graph=graph(&a,now,year.get(),&id,selected,detail);
    if year.get()==date(now).year(){request_animation_frame(move||{
    if let Ok(Some(el))=document().query_selector(".today"){if let Some(parent)=el.parent_element().and_then(|p|p.parent_element()){if let Ok(el)=el.dyn_into::<web_sys::HtmlElement>(){parent.set_scroll_left(el.offset_left()-parent.client_width()/2)}}}
    });}
        view!{
        <div class="heading"><div><small>{if individual{"HABIT"}else if day==now{"TODAY"}else{"HISTORY"}}</small>
        <h1>{title.unwrap_or_else(||date(day).format("%A, %-d %B %Y").to_string())}</h1></div>
        {(individual||day!=now).then(||view!{<button on:click=move |_|home()>"Back to today"</button>})}</div>
        <div class="columns">
        {(!individual).then(||view!{<section class="list">
        <div class="line"><b>{format!("{k} of {n} completed")}</b><strong>{format!("{}%",pct(k,n))}</strong></div>
        <progress max="100" value=pct(k,n)></progress>{items}
        {(n==0).then_some("Tracking hadn’t started yet.")}
        </section>})}
        <section class="stats">
        {metric("Current streak",stats.current," days")}
        {metric("Longest streak",stats.best," days")}
        {metric(if individual{"Completed"}else{"Perfect days"},stats.perfect," days")}
        {if individual{metric("Completion",pct(stats.done,stats.total),"%").into_view()}else{view!{<div class="period">{metric("This week",pct(week.done,week.total),"%")}{metric("This month",pct(month.done,month.total),"%")}</div>}.into_view()}}
        </section></div>
        <section class="activity"><div class="line"><b>"Activity"</b><nav><button aria-label="Previous year" on:click=move |_|year.update(|y|*y-=1)>"‹"</button>{year.get()}<button aria-label="Next year" disabled={year.get()>=date(now).year()} on:click=move |_|year.update(|y|*y+=1)>"›"</button></nav></div>
        {graph}<div class="legend">"Less"{COLORS.into_iter().map(|c|view!{<i style:background=c></i>}).collect_view()}"More"</div></section>
        }.into_view()
        }}
        </Show></div></main>}
}
fn metric(label: &'static str, value: usize, unit: &'static str) -> impl IntoView {
    view! {<div class="metric"><span>{label}</span><b>{value}{unit}</b></div>}
}
fn graph(
    a: &Data,
    now: i32,
    y: i32,
    id: &str,
    selected: RwSignal<Option<i32>>,
    detail: RwSignal<String>,
) -> impl IntoView {
    let first = jan(y);
    let offset = date(first).weekday().num_days_from_monday() as i32;
    let mut cells = vec![];
    for d in first..jan(y + 1) {
        let i = d - first + offset;
        let col = i / 7 + 2;
        let row = i % 7 + 2;
        let (k, n) = a.count(d, id);
        let tip = format!("{} · {k}/{n} · {}%", date(d).format("%d %b %Y"), pct(k, n));
        let month=(date(d).day()==1).then(||view!{<span style=format!("grid-area:1/{col}")>{date(d).format("%b").to_string()}</span>});
        cells.push(view!{ {month}<button class="cell" class:today={d==now} title=tip.clone() aria-label=tip disabled={d>now}
style=format!("grid-area:{row}/{col};background:{}",color(k,n))
on:click=move |_|{selected.set(Some(d));detail.set(String::new());window().scroll_to_with_x_and_y(0.,0.);}></button>});
    }
    view! {<div class="scroll"><div class="grid"><span style="grid-area:2/1">"Mon"</span><span style="grid-area:4/1">"Wed"</span><span style="grid-area:6/1">"Fri"</span><span style="grid-area:8/1">"Sun"</span>{cells}</div></div>}
}
fn edit(s: Store, home: impl Fn() + Copy + 'static) -> impl IntoView {
    let d = s.now.get();
    let p = s.data.with(|a| a.plan(d).unwrap().clone());
    let n = p.habits.len();
    let change = move |f: &dyn Fn(&mut Plan)| {
        let mut p = s.data.with_untracked(|a| a.plan(d).unwrap().clone());
        f(&mut p);
        s.write(json!({"day":d,"plan":p}))
    };
    let add = create_node_ref::<html::Input>();
    view! {<h1>"Settings"</h1><section>
    <label>"Daily goal "{p.goal}" of "{p.base}" proportionally"<input type="number" min="1" max=n prop:value=(p.goal*n).div_ceil(p.base) on:change=move|e|{if let Ok(v)=event_target_value(&e).parse::<usize>(){change(&|p|{p.goal=v.clamp(1,n);p.base=n})}}/></label>
    <p>{format!("Complete at least {} of {n} habits. Changes apply from today.",(p.goal*n).div_ceil(p.base))}</p>
    {p.habits.into_iter().enumerate().map(|(i,h)|view!{
    <div class="edit"><input aria-label="Habit" prop:value=h.name on:change=move|e|{let v=event_target_value(&e);if !v.trim().is_empty(){change(&|p|p.habits[i].name=v.trim().into())}}/>
    <input aria-label="Target" placeholder="Target" prop:value=h.target on:change=move|e|change(&|p|p.habits[i].target=event_target_value(&e))/>
    <button disabled={i==0} on:click=move |_|change(&|p|p.habits.swap(i,i-1))>"↑"</button>
    <button disabled={i+1==n} on:click=move |_|change(&|p|p.habits.swap(i,i+1))>"↓"</button>
    <button disabled={n==1} on:click=move |_|change(&|p|{p.habits.remove(i);})>"Archive"</button></div>}).collect_view()}
    <div class="line"><input node_ref=add placeholder="New habit"/><button class="primary" on:click=move |_|{let name=add.get().unwrap().value();if !name.trim().is_empty(){change(&|p|p.habits.push(Habit{id:format!("{}-{}",js_sys::Date::now(),js_sys::Math::random()),name:name.trim().into(),target:String::new()}))}}>"Add"</button></div>
    <button disabled=move||{s.status.get()!="Synced"} on:click=move |_|spawn_local(async move{if transport("signOut",json!({"scope":"local"}).to_string()).await.is_ok(){home();s.status.set(String::new())}})>"Sign out"</button>
    </section>}
}

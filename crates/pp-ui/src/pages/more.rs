use leptos::prelude::*;

use crate::components::{Icon, PageHeader};
use crate::state::{state, tr, Page};

#[component]
pub fn MorePage() -> impl IntoView {
    let st = state();
    let entries: Vec<(&'static str, &'static str, Page)> = vec![
        ("users", "nav.people", Page::People),
        (
            "clock",
            "nav.history",
            Page::History {
                person: None,
                item: None,
            },
        ),
        ("phone", "nav.contacts", Page::Contacts),
        ("map", "nav.map", Page::Map),
        ("share", "nav.share", Page::Share),
        ("settings", "nav.settings", Page::Settings),
    ];
    view! {
        <div class="page">
            <PageHeader title=Signal::derive(move || tr("nav.more"))/>
            <ul class="list">
                {entries.into_iter().map(|(icon, key, page)| view! {
                    <li class="list-item">
                        <button class="list-btn" type="button" on:click=move |_| st.go(page.clone())>
                            <Icon name=icon/>
                            <span>{move || tr(key)}</span>
                        </button>
                    </li>
                }).collect_view()}
            </ul>
            <div class="emergency">
                <button class="btn btn-danger btn-block" type="button"
                    on:click=move |_| st.go(Page::Sos)>
                    <Icon name="sos"/>
                    <span>{move || tr("home.emergency")}</span>
                </button>
            </div>
            <p class="muted small">{move || tr("app.disclaimer_short")}</p>
        </div>
    }
}

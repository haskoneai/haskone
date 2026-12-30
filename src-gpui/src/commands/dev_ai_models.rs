//! The work of the Models tab's local models: the stack's llama.cpp as a gateway with its
//! models, and at the user's request a download from Hugging Face by name,
//! its cancellation, removing a model, loading one into memory or freeing it
//! (`haskone_core::llamacpp`), and searching Hugging Face
//! (`haskone_core::model_library`). A download runs on a thread of its own
//! and can take minutes; each poll reads its progress. When it ends,
//! llama.cpp is linked behind the router again so the new model is served at
//! once (`haskone_core::ai_link`).

use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use haskone_core::stack::Stack;
use haskone_core::{llamacpp, model_library, model_names};

use crate::dev_page::{
    DevGateway, DevLocalModel, DevModelChange, DevModelFound, DevModelSearch, DevPull,
};

static PULL: Mutex<Option<DevPull>> = Mutex::new(None);
static SEARCH: Mutex<Option<DevModelSearch>> = Mutex::new(None);

const SEARCH_TIMEOUT: Duration = Duration::from_secs(15);
/// Twenty results carry their chat templates, some of them long.
const MAX_SEARCH_BYTES: usize = 4 * 1024 * 1024;

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|e| e.into_inner())
}

/// The download under way, or the last one's end.
pub(super) fn pulling() -> Option<DevPull> {
    held(&PULL).clone()
}

/// The last search on Hugging Face, or the one under way.
pub(super) fn searched() -> Option<DevModelSearch> {
    held(&SEARCH).clone()
}

/// The stack's llama.cpp while it answers, with its models.
pub(super) fn engine(stack: &Stack) -> Option<DevGateway> {
    let port = stack.llamacpp_port()?;
    let models: Vec<DevLocalModel> = llamacpp::models(port)?
        .into_iter()
        .filter(llamacpp::Model::ready)
        .map(|m| DevLocalModel {
            loaded: m.loaded(),
            loading: m.status == "loading",
            failed: m.failed,
            own: !m.downloaded(),
            name: m.name,
            size: m.size,
        })
        .collect();
    Some(DevGateway {
        id: llamacpp::ID.to_owned(),
        name: "llama.cpp".to_owned(),
        based_on: None,
        port,
        api: llamacpp::api(port),
        dashboard: Some(llamacpp::dashboard(port)),
        version: None,
        models: Some(models.len()),
        router: false,
        linked: false,
        local_models: models,
    })
}

/// Carries out `change` on the model `name`. The answer is the notice; a
/// download's progress shows on the page.
pub(super) fn change(
    root: &std::path::Path,
    name: &str,
    change: DevModelChange,
) -> Result<String, String> {
    let stack = Stack::load(root).map_err(|p| p.message)?;
    let port = stack
        .llamacpp_port()
        .ok_or_else(|| argus_core::tr!("app.invalidRequest"))?;
    let title = model_names::friendly(name).title;
    match change {
        DevModelChange::Download => download(&stack, port, name),
        DevModelChange::Cancel => {
            llamacpp::cancel(port, name)?;
            Ok(argus_core::tr!("stack.ai.local.cancelled", name = title))
        }
        DevModelChange::Remove => {
            llamacpp::remove(port, name)?;
            Ok(argus_core::tr!("stack.ai.modelRemoved", name = title))
        }
        DevModelChange::Load => {
            llamacpp::set_loaded(port, name, true)?;
            Ok(argus_core::tr!("stack.ai.local.loadStarted", name = title))
        }
        DevModelChange::Unload => {
            llamacpp::set_loaded(port, name, false)?;
            Ok(argus_core::tr!("stack.ai.local.unloaded", name = title))
        }
    }
}

fn download(stack: &Stack, port: u16, name: &str) -> Result<String, String> {
    let name =
        llamacpp::model_name(name).ok_or_else(|| argus_core::tr!("stack.ai.modelInvalid"))?;
    {
        let mut pull = held(&PULL);
        if pull.as_ref().is_some_and(|p| !p.finished) {
            return Err(argus_core::tr!("stack.ai.modelBusy"));
        }
        *pull = Some(DevPull {
            name: name.clone(),
            ..DevPull::default()
        });
    }
    let router = stack.freellmapi_port();
    let data = stack.path("data");
    let title = model_names::friendly(&name).title;
    let spawned = std::thread::Builder::new()
        .name("model-download".into())
        .spawn(move || {
            let mut step = |done: u64, total: u64| {
                if let Some(pull) = held(&PULL).as_mut() {
                    pull.done = done;
                    pull.total = (total > 0).then_some(total);
                }
            };
            let result = llamacpp::pull(port, &name, &mut step);
            if result.is_ok()
                && let Some(router) = router
            {
                let _ = haskone_core::ai_link::link_engine(&data, router, port);
            }
            if let Some(pull) = held(&PULL).as_mut() {
                pull.finished = true;
                pull.error = result.err().filter(|e| e != llamacpp::CANCELLED);
            }
        });
    if spawned.is_err() {
        *held(&PULL) = None;
        return Err(argus_core::tr!("app.invalidRequest"));
    }
    Ok(argus_core::tr!("stack.ai.modelDownloading", name = title))
}

/// Searches Hugging Face for `query` in the background; an empty one clears
/// the results. Only what the user typed is sent.
pub(super) fn search(query: &str) -> Result<(), String> {
    let query = query.trim().to_owned();
    let Some(url) = model_library::search_url(&query) else {
        *held(&SEARCH) = None;
        return Ok(());
    };
    let url = url
        .parse()
        .map_err(|_| argus_core::tr!("app.invalidRequest"))?;
    *held(&SEARCH) = Some(DevModelSearch {
        query: query.clone(),
        running: true,
        ..DevModelSearch::default()
    });
    crate::async_runtime::spawn(async move {
        let body = crate::update_transport::fetch(url, SEARCH_TIMEOUT, MAX_SEARCH_BYTES).await;
        let found = body
            .ok()
            .flatten()
            .and_then(|body| model_library::parse_search(&body));
        // A later search may have taken its place.
        if let Some(search) = held(&SEARCH).as_mut().filter(|s| s.query == query) {
            search.running = false;
            search.failed = found.is_none();
            search.models = found
                .unwrap_or_default()
                .into_iter()
                .map(|m| DevModelFound {
                    name: m.name,
                    size: m.size,
                    downloads: m.downloads,
                })
                .collect();
        }
    });
    Ok(())
}

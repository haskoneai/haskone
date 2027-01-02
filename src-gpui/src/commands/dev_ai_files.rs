//! Saves the chats with hask as files and brings chats in from files
//! (`haskone_core::chat_files`); the answer is the notice. Neither a path
//! nor what a chat says goes into the logs.

use std::fs;

use haskone_core::chat_files::{self, Brought, NotBrought, Words};

use crate::dev_page::DevChatFile;
use crate::native_runtime::Host;

pub fn dev_ai_chat_file(host: &Host, file: DevChatFile) -> Result<String, String> {
    let port = super::dev_ai_router::port(host)?;
    match file {
        DevChatFile::Export { id, form, path } => {
            let words = Words {
                you: argus_core::tr!("stack.ai.talk.files.you"),
                picture: argus_core::tr!("stack.ai.talk.files.picture"),
            };
            let (text, count) = chat_files::export(port, id, form, &words)?;
            fs::write(path, text).map_err(|_| argus_core::tr!("stack.ai.talk.files.unwritten"))?;
            Ok(argus_core::tr!(
                "stack.ai.talk.files.exported",
                count = count
            ))
        }
        DevChatFile::Import { path } => {
            let file = fs::File::open(path)
                .map_err(|_| argus_core::tr!("stack.ai.talk.files.unreadable"))?;
            let done = chat_files::import(port, file);
            super::dev_ai_router::list_chats(port);
            match done {
                Ok(brought) => Ok(told(brought)),
                Err(NotBrought::NoChats) => Err(argus_core::tr!("stack.ai.talk.files.none")),
                Err(NotBrought::Large) => Err(argus_core::tr!("stack.ai.talk.files.large")),
                Err(NotBrought::Stopped(brought)) => Err(format!(
                    "{} {}",
                    argus_core::tr!("stack.ai.talk.files.broken"),
                    told(brought)
                )),
                Err(NotBrought::Router(why)) => Err(why),
            }
        }
    }
}

/// How many chats were brought in, and how many were not and why.
fn told(brought: Brought) -> String {
    let mut said = vec![argus_core::tr!(
        "stack.ai.talk.files.imported",
        count = brought.new
    )];
    if brought.known > 0 {
        said.push(argus_core::tr!(
            "stack.ai.talk.files.known",
            count = brought.known
        ));
    }
    if brought.refused > 0 {
        said.push(argus_core::tr!(
            "stack.ai.talk.files.refused",
            count = brought.refused
        ));
    }
    said.join(" ")
}

#[cfg(test)]
mod tests {
    use super::{Brought, told};

    #[test]
    fn only_what_happened_is_told() {
        // The texts themselves are not loaded in tests.
        let brought = |known, refused| {
            told(Brought {
                new: 41,
                known,
                refused,
            })
        };
        let (new, known, all) = (brought(0, 0), brought(52, 0), brought(52, 63));
        assert!(known.starts_with(&new) && known.len() > new.len());
        assert!(all.starts_with(&known) && all.len() > known.len());
    }
}

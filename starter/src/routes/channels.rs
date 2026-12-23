use taoh::auth::Auth;
use taoh::broadcast::Channels;
use taoh::routing::Params;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("users.{id}", |auth: Auth<User>, Params(id): Params<u64>| async move {
        Ok(auth.id().await? == Some(id))
    });
}

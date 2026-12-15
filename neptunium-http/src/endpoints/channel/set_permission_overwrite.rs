use bon::Builder;
use neptunium_model::{
    channel::PermissionOverwriteEntity,
    guild::permissions::Permissions,
    id::{Id, marker::ChannelMarker},
};
use reqwest::Method;

use crate::{endpoints::Endpoint, request::Request};

#[derive(Builder, Copy, Clone, Debug)]
pub struct PermissionOverwriteUpdate {
    /// Set to `None` to reset.
    pub allow: Option<Permissions>,
    /// Set to `None` to reset.
    pub deny: Option<Permissions>,
    pub entity: PermissionOverwriteEntity,
}

#[derive(Builder, Copy, Clone, Debug)]
pub struct SetPermissionOverwrite {
    pub channel_id: Id<ChannelMarker>,
    pub overwrite: PermissionOverwriteUpdate,
}

impl Endpoint for SetPermissionOverwrite {
    type Response = ();

    fn into_request(self) -> crate::request::Request {
        #[derive(serde::Serialize)]
        struct Body {
            #[serde(rename = "type")]
            r#type: u8,
            #[serde(skip_serializing_if = "Option::is_none")]
            allow: Option<Permissions>,
            #[serde(skip_serializing_if = "Option::is_none")]
            deny: Option<Permissions>,
        }

        let body = Body {
            r#type: self.overwrite.entity.type_as_u8(),
            allow: self.overwrite.allow,
            deny: self.overwrite.deny,
        };

        Request::builder()
            .method(Method::PUT)
            .body(serde_json::to_string(&body).unwrap())
            .path(format!(
                "/channels/{}/permissions/{}",
                self.channel_id,
                self.overwrite.entity.id()
            ))
            .build()
    }
}

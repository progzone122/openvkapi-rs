use derive_builder::Builder;
use serde::Serialize;
use strum_macros::AsRefStr;

use crate::error::ApiError;
use crate::methods::{ApiRequest, RequestBuilder};
use crate::models::ovk::{AboutInstanceResponse, TestResponse};
use crate::client::Client;
use crate::utils;

pub struct OvkMethods<'a> {
    client: &'a Client,
}

impl<'a> OvkMethods<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Returns the information about access token.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/test
    pub fn test(&'a self) -> ApiRequest<'a, TestParams, TestResponse> {
        ApiRequest::new(
            self.client,
            "ovk.test", 
            TestParamsBuilder::default()
                .build()
                .unwrap()
        )
    }

    /// Returns the OpenVK version installed on an instance.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/version
    pub fn version(&'a self) -> ApiRequest<'a, VersionParams, String> {
        ApiRequest::new(
            self.client,
            "ovk.version",
            VersionParamsBuilder::default()
                .build()
                .unwrap()
        )
    }

    /// Returns: "крылышки".
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/chickenWings
    pub fn chicken_wings(&'a self) -> ApiRequest<'a, (), String> {
        ApiRequest::new(
            self.client,
            "ovk.chicken_wings",
            ()
        )
    }

    /// Returns information about the instance, including stats, administrators, most popular groups and links.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/aboutInstance
    pub fn about_instance(&'a self) -> AboutInstanceRequest<'a> {
        AboutInstanceRequest::new(self.client)
    }
}

// test
#[derive(Default, Builder, Serialize)]
#[builder(setter(into))]
pub struct TestParams {}

// version
#[derive(Default, Builder, Serialize)]
#[builder(setter(into))]
pub struct VersionParams {}

// about_instance
#[derive(Debug, Serialize)]
pub struct AboutInstanceRequest<'a> {
    #[serde(skip)]
    client: &'a Client,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    admin_fields: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    group_fields: Option<String>,
}

#[derive(Debug, Clone, Copy, AsRefStr, Serialize)]
#[strum(serialize_all = "snake_case")]
pub enum AboutInstanceFields {
    Statistics,
    Administrators,
    PopularGroups,
    Links
}

impl<'a> AboutInstanceRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            fields: None,
            admin_fields: None,
            group_fields: None,
        }
    }

    pub fn fields<I>(mut self, v: I) -> Self
    where
        I: IntoIterator<Item = AboutInstanceFields>,
    {
        self.fields = Some(utils::csv(
            v.into_iter().map(|f| f.as_ref().to_owned()),
        ));
        self
    }

    pub fn admin_fields<I>(mut self, v: I) -> Self
    where
        I: IntoIterator<Item = AboutInstanceFields>,
    {
        self.admin_fields = Some(utils::csv(
            v.into_iter().map(|f| f.as_ref().to_owned()),
        ));
        self
    }

    pub fn group_fields<I>(mut self, v: I) -> Self
    where
        I: IntoIterator<Item = AboutInstanceFields>,
    {
        self.group_fields = Some(utils::csv(
            v.into_iter().map(|f| f.as_ref().to_owned()),
        ));
        self
    }
    
    pub async fn send(self) -> Result<AboutInstanceResponse, ApiError> {
        ApiRequest::new(self.client, "ovk.aboutInstance", self)
            .get()
            .send()
            .await
    }
}
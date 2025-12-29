use async_trait::async_trait;
use derive_builder::Builder;
use serde::Serialize;

use crate::methods::{ApiRequest, RequestBuilder};
use crate::models::ovk::{AboutInstanceResponse, TestResponse};
use crate::{client::Client, error::ApiError};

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
    pub fn chicken_wings(&'a self) -> ApiRequest<'a, ChickenWingsParams, String> {
        ApiRequest::new(
            self.client,
            "ovk.chicken_wings",
            ChickenWingsParamsBuilder::default()
                .build()
                .unwrap()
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

// chicken_wings
#[derive(Default, Builder, Serialize)]
#[builder(setter(into))]
pub struct ChickenWingsParams {}

pub struct ChickenWingsRequest<'a> {
    client: &'a Client,
    builder: ChickenWingsParamsBuilder
}

impl<'a> ChickenWingsRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            builder: ChickenWingsParamsBuilder::default(),
        }
    }
}

#[async_trait]
impl<'a> RequestBuilder for ChickenWingsRequest<'a> {
    type Response = String;

    async fn send(self) -> Result<Self::Response, ApiError> {
        let params = self.builder.build().map_err(|e| ApiError::Builder(e.to_string()))?;
        self.client.call("ovk.chickenWings", &params).await
    }
}

// about_instance
#[derive(Default, Builder, Serialize)]
#[builder(setter(into))]
pub struct AboutInstanceParams {
    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    fields: Option<Vec<AboutInstanceFields>>,

    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    admin_fields: Option<Vec<AboutInstanceFields>>,

    #[builder(default)]
    #[serde(skip_serializing_if = "Option::is_none")]
    group_fields: Option<Vec<AboutInstanceFields>>,
}

#[derive(Serialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum AboutInstanceFields {
    Statistics,
    Administrators,
    PopularGroups,
    Links
}

pub struct AboutInstanceRequest<'a> {
    client: &'a Client,
    builder: AboutInstanceParamsBuilder,
}

impl<'a> AboutInstanceRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            builder: AboutInstanceParamsBuilder::default(),
        }
    }

    pub fn fields(mut self, v: impl Into<Vec<AboutInstanceFields>>) -> Self {
        self.builder.fields(Some(v.into()));
        self
    }

    pub fn admin_fields(mut self, v: impl Into<Vec<AboutInstanceFields>>) -> Self {
        self.builder.admin_fields(Some(v.into()));
        self
    }

    pub fn group_fields(mut self, v: impl Into<Vec<AboutInstanceFields>>) -> Self {
        self.builder.group_fields(Some(v.into()));
        self
    }
}

#[async_trait]
impl<'a> RequestBuilder for AboutInstanceRequest<'a> {
    type Response = AboutInstanceResponse;

    async fn send(self) -> Result<Self::Response, ApiError> {
        let params = self.builder.build().map_err(|e| ApiError::Builder(e.to_string()))?;
        self.client.call("ovk.aboutInstance", &params).await
    }
}
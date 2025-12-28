use async_trait::async_trait;
use derive_builder::Builder;
use serde::Serialize;

use crate::methods::RequestBuilder;
use crate::models::ovk::AboutInstanceResponse;
use crate::{client::Client, error::ApiError};

pub struct OvkCategory<'a> {
    client: &'a Client,
}

impl<'a> OvkCategory<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Returns the information about access token.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/test
    pub fn test(&'a self) -> TestRequest<'a> {
        TestRequest::new(self.client)
    }

    /// Returns the OpenVK version installed on an instance.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/version
    pub fn version(&'a self) -> VersionRequest<'a> {
        VersionRequest::new(self.client)
    }

    /// Returns: "крылышки".
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/chickenWings
    pub fn chicken_wings(&'a self) -> ChickenWingsRequest<'a> {
        ChickenWingsRequest::new(self.client)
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

pub struct TestRequest<'a> {
    client: &'a Client,
    builder: TestParamsBuilder
}

impl<'a> TestRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            builder: TestParamsBuilder::default(),
        }
    }
}

#[async_trait]
impl<'a> RequestBuilder for TestRequest<'a> {
    type Response = String;

    async fn send(self) -> Result<Self::Response, ApiError> {
        let params = self.builder.build().map_err(|e| ApiError::Builder(e.to_string()))?;
        self.client.call("ovk.test", &params).await
    }
}

// version
#[derive(Default, Builder, Serialize)]
#[builder(setter(into))]
pub struct VersionParams {}

pub struct VersionRequest<'a> {
    client: &'a Client,
    builder: VersionParamsBuilder
}

impl<'a> VersionRequest<'a> {
    pub fn new(client: &'a Client) -> Self {
        Self {
            client,
            builder: VersionParamsBuilder::default(),
        }
    }
}

#[async_trait]
impl<'a> RequestBuilder for VersionRequest<'a> {
    type Response = String;

    async fn send(self) -> Result<Self::Response, ApiError> {
        let params = self.builder.build().map_err(|e| ApiError::Builder(e.to_string()))?;
        self.client.call("ovk.version", &params).await
    }
}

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
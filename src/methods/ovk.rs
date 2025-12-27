// use serde_json::Value;

use crate::models::ovk::{AboutInstanceResponse, TestResponse};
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
    pub async fn get_test(&self) -> Result<TestResponse, ApiError> {
        self.client.call("ovk.test", &[]).await
    }

    /// Returns the OpenVK version installed on an instance.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/version
    pub async fn get_version(&self) -> Result<String, ApiError> {
        self.client.call("ovk.version", &[]).await
    }

    /// Returns: "крылышки".
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/chickenWings
    pub async fn get_chicken_wings(&self) -> Result<String, ApiError> {
        self.client.call("ovk.chickenWings", &[]).await
    }

    /// Returns information about the instance, including stats, administrators, most popular groups and links.
    ///
    /// https://docs.ovk.to/openvk_engine/api/methods/ovk/aboutInstance
    pub async fn get_about_instance(&self) -> Result<AboutInstanceResponse, ApiError> {
        self.client.call("ovk.aboutInstance", &[]).await
    }
}

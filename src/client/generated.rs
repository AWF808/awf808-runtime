// Generated from the interface of AWF808 Cloud. Do not edit.
// It holds only the operations of a node and its sessions.

/// Version of the interface that this client speaks.
pub const INTERFACE_VERSION: &str = "1.0";
/// How long a claim lives without a renewal, and how often it is renewed.
pub const LEASE_SECONDS: u64 = 20;
pub const LEASE_RENEW_SECONDS: u64 = 5;
#[allow(unused_imports)]
pub use progenitor_client::{ByteStream, ClientInfo, Error, ResponseValue};
#[allow(unused_imports)]
use progenitor_client::{encode_path, ClientHooks, OperationInfo, RequestBuilderExt};
/// Types used as operation parameters and responses.
#[allow(clippy::all)]
pub mod types {
    /// Error types.
    pub mod error {
        /// Error from a `TryFrom` or `FromStr` implementation.
        pub struct ConversionError(::std::borrow::Cow<'static, str>);
        impl ::std::error::Error for ConversionError {}
        impl ::std::fmt::Display for ConversionError {
            fn fmt(
                &self,
                f: &mut ::std::fmt::Formatter<'_>,
            ) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }
        impl ::std::fmt::Debug for ConversionError {
            fn fmt(
                &self,
                f: &mut ::std::fmt::Formatter<'_>,
            ) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Debug::fmt(&self.0, f)
            }
        }
        impl From<&'static str> for ConversionError {
            fn from(value: &'static str) -> Self {
                Self(value.into())
            }
        }
        impl From<String> for ConversionError {
            fn from(value: String) -> Self {
                Self(value.into())
            }
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "decision_ids"
    ///  ],
    ///  "properties": {
    ///    "decision_ids": {
    ///      "description": "Decisions placed in front of the worker in this session.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Acknowledge {
        ///Decisions placed in front of the worker in this session.
        pub decision_ids: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&Acknowledge> for Acknowledge {
        fn from(value: &Acknowledge) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "agent_id",
    ///    "agent_name",
    ///    "assignment_id",
    ///    "attachments",
    ///    "attempt_id",
    ///    "authority",
    ///    "committed_at",
    ///    "id",
    ///    "material_digest",
    ///    "material_version_id",
    ///    "number",
    ///    "provider_key"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "agent_name": {
    ///      "type": "string"
    ///    },
    ///    "assignment_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "attachments": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "attempt_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "authority": {},
    ///    "committed_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "material_digest": {
    ///      "type": "string"
    ///    },
    ///    "material_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "number": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "provider_key": {
    ///      "type": "string"
    ///    },
    ///    "provider_reference": {
    ///      "type": "string"
    ///    },
    ///    "responded_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "response": {
    ///      "$ref": "#/components/schemas/ResponseKind"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ActionCall {
        pub agent_id: ::uuid::Uuid,
        pub agent_name: ::std::string::String,
        pub assignment_id: ::uuid::Uuid,
        pub attachments: ::std::vec::Vec<::uuid::Uuid>,
        pub attempt_id: ::uuid::Uuid,
        pub authority: ::serde_json::Value,
        pub committed_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub id: ::uuid::Uuid,
        pub material_digest: ::std::string::String,
        pub material_version_id: ::uuid::Uuid,
        pub number: i64,
        pub provider_key: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub provider_reference: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub responded_at: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub response: ::std::option::Option<ResponseKind>,
    }
    impl ::std::convert::From<&ActionCall> for ActionCall {
        fn from(value: &ActionCall) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "unresolved",
    ///    "confirmed",
    ///    "no_effect",
    ///    "conflicting"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum ActionStatus {
        #[serde(rename = "unresolved")]
        Unresolved,
        #[serde(rename = "confirmed")]
        Confirmed,
        #[serde(rename = "no_effect")]
        NoEffect,
        #[serde(rename = "conflicting")]
        Conflicting,
    }
    impl ::std::convert::From<&Self> for ActionStatus {
        fn from(value: &ActionStatus) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for ActionStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Unresolved => f.write_str("unresolved"),
                Self::Confirmed => f.write_str("confirmed"),
                Self::NoEffect => f.write_str("no_effect"),
                Self::Conflicting => f.write_str("conflicting"),
            }
        }
    }
    impl ::std::str::FromStr for ActionStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "unresolved" => Ok(Self::Unresolved),
                "confirmed" => Ok(Self::Confirmed),
                "no_effect" => Ok(Self::NoEffect),
                "conflicting" => Ok(Self::Conflicting),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ActionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for ActionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ActionStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Who caused a change. `id` is the immutable identity, `name` a label only.
    ///{
    ///  "description": "Who caused a change. `id` is the immutable identity, `name` a label only.",
    ///  "type": "object",
    ///  "required": [
    ///    "kind",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/ActorKind"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Actor {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::uuid::Uuid>,
        pub kind: ActorKind,
        pub name: ::std::string::String,
    }
    impl ::std::convert::From<&Actor> for Actor {
        fn from(value: &Actor) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "user",
    ///    "agent",
    ///    "node",
    ///    "system"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum ActorKind {
        #[serde(rename = "user")]
        User,
        #[serde(rename = "agent")]
        Agent,
        #[serde(rename = "node")]
        Node,
        #[serde(rename = "system")]
        System,
    }
    impl ::std::convert::From<&Self> for ActorKind {
        fn from(value: &ActorKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for ActorKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::User => f.write_str("user"),
                Self::Agent => f.write_str("agent"),
                Self::Node => f.write_str("node"),
                Self::System => f.write_str("system"),
            }
        }
    }
    impl ::std::str::FromStr for ActorKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "user" => Ok(Self::User),
                "agent" => Ok(Self::Agent),
                "node" => Ok(Self::Node),
                "system" => Ok(Self::System),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ActorKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for ActorKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ActorKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "description",
    ///    "harness",
    ///    "id",
    ///    "name",
    ///    "revision",
    ///    "seats",
    ///    "status",
    ///    "workspace_id"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "guidance": {
    ///      "$ref": "#/components/schemas/AgentGuidance"
    ///    },
    ///    "harness": {
    ///      "$ref": "#/components/schemas/HarnessKind"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "model": {
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "reasoning_effort": {
    ///      "type": "string"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "seats": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/AgentSeat"
    ///      }
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/AgentStatus"
    ///    },
    ///    "workspace_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Agent {
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub description: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub guidance: ::std::option::Option<AgentGuidance>,
        pub harness: HarnessKind,
        pub id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<::std::string::String>,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reasoning_effort: ::std::option::Option<::std::string::String>,
        pub revision: i64,
        pub seats: ::std::vec::Vec<AgentSeat>,
        pub status: AgentStatus,
        pub workspace_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&Agent> for Agent {
        fn from(value: &Agent) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "criteria",
    ///    "instructions",
    ///    "intent",
    ///    "title"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "constraints": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "criteria": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Criterion"
    ///      }
    ///    },
    ///    "evidence": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "fields": {
    ///      "default": {},
    ///      "type": "object",
    ///      "additionalProperties": true
    ///    },
    ///    "inputs": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/InputRef"
    ///      }
    ///    },
    ///    "instructions": {
    ///      "type": "string"
    ///    },
    ///    "intent": {
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "type": "string"
    ///    },
    ///    "next_seat": {
    ///      "description": "Name of a seat on the same team.",
    ///      "type": "string"
    ///    },
    ///    "subject": {
    ///      "$ref": "#/components/schemas/SubjectRef"
    ///    },
    ///    "title": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct AgentCreateTask {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub claim: ::std::option::Option<Claim>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub constraints: ::std::vec::Vec<::std::string::String>,
        pub criteria: ::std::vec::Vec<Criterion>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub evidence: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub fields: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub inputs: ::std::vec::Vec<InputRef>,
        pub instructions: ::std::string::String,
        pub intent: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub kind: ::std::option::Option<::std::string::String>,
        ///Name of a seat on the same team.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_seat: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subject: ::std::option::Option<SubjectRef>,
        pub title: ::std::string::String,
    }
    impl ::std::convert::From<&AgentCreateTask> for AgentCreateTask {
        fn from(value: &AgentCreateTask) -> Self {
            value.clone()
        }
    }
    ///Advisory expertise and behavior. Assignment and authority remain seat-scoped.
    ///{
    ///  "description": "Advisory expertise and behavior. Assignment and authority remain seat-scoped.",
    ///  "type": "object",
    ///  "required": [
    ///    "constraints",
    ///    "instructions",
    ///    "specialization"
    ///  ],
    ///  "properties": {
    ///    "constraints": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "instructions": {
    ///      "type": "string"
    ///    },
    ///    "specialization": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct AgentGuidance {
        pub constraints: ::std::vec::Vec<::std::string::String>,
        pub instructions: ::std::string::String,
        pub specialization: ::std::vec::Vec<::std::string::String>,
    }
    impl ::std::convert::From<&AgentGuidance> for AgentGuidance {
        fn from(value: &AgentGuidance) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "assignment_id",
    ///    "seat_id",
    ///    "seat_name",
    ///    "since",
    ///    "team_id",
    ///    "team_name"
    ///  ],
    ///  "properties": {
    ///    "assignment_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "seat_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "seat_name": {
    ///      "type": "string"
    ///    },
    ///    "since": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct AgentSeat {
        pub assignment_id: ::uuid::Uuid,
        pub seat_id: ::uuid::Uuid,
        pub seat_name: ::std::string::String,
        pub since: ::chrono::DateTime<::chrono::offset::Utc>,
        pub team_id: ::uuid::Uuid,
        pub team_name: ::std::string::String,
    }
    impl ::std::convert::From<&AgentSeat> for AgentSeat {
        fn from(value: &AgentSeat) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "active",
    ///    "retired"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum AgentStatus {
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "retired")]
        Retired,
    }
    impl ::std::convert::From<&Self> for AgentStatus {
        fn from(value: &AgentStatus) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for AgentStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Active => f.write_str("active"),
                Self::Retired => f.write_str("retired"),
            }
        }
    }
    impl ::std::str::FromStr for AgentStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "active" => Ok(Self::Active),
                "retired" => Ok(Self::Retired),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for AgentStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for AgentStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for AgentStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "fully_aligned",
    ///    "partly_aligned",
    ///    "misaligned",
    ///    "insufficient_context"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum Alignment {
        #[serde(rename = "fully_aligned")]
        FullyAligned,
        #[serde(rename = "partly_aligned")]
        PartlyAligned,
        #[serde(rename = "misaligned")]
        Misaligned,
        #[serde(rename = "insufficient_context")]
        InsufficientContext,
    }
    impl ::std::convert::From<&Self> for Alignment {
        fn from(value: &Alignment) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for Alignment {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::FullyAligned => f.write_str("fully_aligned"),
                Self::PartlyAligned => f.write_str("partly_aligned"),
                Self::Misaligned => f.write_str("misaligned"),
                Self::InsufficientContext => f.write_str("insufficient_context"),
            }
        }
    }
    impl ::std::str::FromStr for Alignment {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "fully_aligned" => Ok(Self::FullyAligned),
                "partly_aligned" => Ok(Self::PartlyAligned),
                "misaligned" => Ok(Self::Misaligned),
                "insufficient_context" => Ok(Self::InsufficientContext),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for Alignment {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for Alignment {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for Alignment {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "alignment",
    ///    "at",
    ///    "choice_id",
    ///    "id",
    ///    "reason",
    ///    "reviewer"
    ///  ],
    ///  "properties": {
    ///    "alignment": {
    ///      "$ref": "#/components/schemas/Alignment"
    ///    },
    ///    "at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "choice_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "correction": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "report_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "reviewer": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct AlignmentAssessment {
        pub alignment: Alignment,
        pub at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub choice_id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub correction: ::std::option::Option<::std::string::String>,
        pub id: ::uuid::Uuid,
        pub reason: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub report_id: ::std::option::Option<::uuid::Uuid>,
        pub reviewer: Actor,
    }
    impl ::std::convert::From<&AlignmentAssessment> for AlignmentAssessment {
        fn from(value: &AlignmentAssessment) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "choice"
    ///  ],
    ///  "properties": {
    ///    "choice": {
    ///      "type": "string"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "text": {
    ///      "description": "Free-form fact or explanation supplied with the choice.",
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct AnswerInput {
        pub choice: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reason: ::std::option::Option<::std::string::String>,
        ///Free-form fact or explanation supplied with the choice.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub text: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&AnswerInput> for AnswerInput {
        fn from(value: &AnswerInput) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "attachments",
    ///    "current",
    ///    "destination",
    ///    "material_digest",
    ///    "material_version_id",
    ///    "operation",
    ///    "subject"
    ///  ],
    ///  "properties": {
    ///    "attachments": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "current": {
    ///      "description": "False once an answer, attachment, target or rule changed.",
    ///      "type": "boolean"
    ///    },
    ///    "destination": {
    ///      "type": "string"
    ///    },
    ///    "material_digest": {
    ///      "type": "string"
    ///    },
    ///    "material_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "subject": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ApprovalPreview {
        pub attachments: ::std::vec::Vec<::uuid::Uuid>,
        ///False once an answer, attachment, target or rule changed.
        pub current: bool,
        pub destination: ::std::string::String,
        pub material_digest: ::std::string::String,
        pub material_version_id: ::uuid::Uuid,
        pub operation: ::std::string::String,
        pub subject: ::std::string::String,
    }
    impl ::std::convert::From<&ApprovalPreview> for ApprovalPreview {
        fn from(value: &ApprovalPreview) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "material_version_id",
    ///    "operation"
    ///  ],
    ///  "properties": {
    ///    "material_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct ApprovalSubject {
        pub material_version_id: ::uuid::Uuid,
        pub operation: ::std::string::String,
    }
    impl ::std::convert::From<&ApprovalSubject> for ApprovalSubject {
        fn from(value: &ApprovalSubject) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "accessible",
    ///    "artifact_id",
    ///    "created_at",
    ///    "created_by",
    ///    "digest",
    ///    "id",
    ///    "media_type",
    ///    "name",
    ///    "purpose",
    ///    "shares",
    ///    "size",
    ///    "sources",
    ///    "team_id",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "accessible": {
    ///      "type": "boolean"
    ///    },
    ///    "artifact_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "attempt_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "created_by": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "digest": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "media_type": {
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "purpose": {
    ///      "type": "string"
    ///    },
    ///    "shares": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Share"
    ///      }
    ///    },
    ///    "size": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "sources": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "version": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ArtifactVersion {
        pub accessible: bool,
        pub artifact_id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attempt_id: ::std::option::Option<::uuid::Uuid>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub created_by: Actor,
        pub digest: ::std::string::String,
        pub id: ::uuid::Uuid,
        pub media_type: ::std::string::String,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub occurrence_id: ::std::option::Option<::uuid::Uuid>,
        pub purpose: ::std::string::String,
        pub shares: ::std::vec::Vec<Share>,
        pub size: i64,
        pub sources: ::std::vec::Vec<::uuid::Uuid>,
        pub team_id: ::uuid::Uuid,
        pub version: i64,
    }
    impl ::std::convert::From<&ArtifactVersion> for ArtifactVersion {
        fn from(value: &ArtifactVersion) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/ArtifactVersion"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ArtifactVersionCommitted {
        pub data: ArtifactVersion,
        pub reference: Reference,
    }
    impl ::std::convert::From<&ArtifactVersionCommitted> for ArtifactVersionCommitted {
        fn from(value: &ArtifactVersionCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "agent_id",
    ///    "agent_name",
    ///    "id",
    ///    "permissions",
    ///    "seat_id",
    ///    "started_at"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "agent_name": {
    ///      "type": "string"
    ///    },
    ///    "end_reason": {
    ///      "type": "string"
    ///    },
    ///    "ended_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "permissions": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Permission"
    ///      }
    ///    },
    ///    "seat_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "started_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Assignment {
        pub agent_id: ::uuid::Uuid,
        pub agent_name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub end_reason: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ended_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub id: ::uuid::Uuid,
        pub permissions: ::std::vec::Vec<Permission>,
        pub seat_id: ::uuid::Uuid,
        pub started_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }
    impl ::std::convert::From<&Assignment> for Assignment {
        fn from(value: &Assignment) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "agent_id",
    ///    "agent_name",
    ///    "assignment_id",
    ///    "configuration",
    ///    "evidence",
    ///    "generation",
    ///    "harness",
    ///    "id",
    ///    "inputs",
    ///    "node_id",
    ///    "number",
    ///    "progress",
    ///    "seat_id",
    ///    "seat_name",
    ///    "session_id",
    ///    "started_at",
    ///    "task_revision",
    ///    "team_definition_revision"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "agent_name": {
    ///      "type": "string"
    ///    },
    ///    "assignment_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "checkpoint_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "configuration": {},
    ///    "end": {
    ///      "$ref": "#/components/schemas/AttemptEnd"
    ///    },
    ///    "end_reason": {
    ///      "type": "string"
    ///    },
    ///    "ended_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "evidence": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "generation": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "harness": {
    ///      "$ref": "#/components/schemas/HarnessKind"
    ///    },
    ///    "harness_version": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "inputs": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/InputRef"
    ///      }
    ///    },
    ///    "model": {
    ///      "type": "string"
    ///    },
    ///    "node_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "number": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "progress": {
    ///      "$ref": "#/components/schemas/Progress"
    ///    },
    ///    "provider": {
    ///      "type": "string"
    ///    },
    ///    "seat_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "seat_name": {
    ///      "type": "string"
    ///    },
    ///    "session_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "started_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "task_revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "team_definition_revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "usage": {}
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Attempt {
        pub agent_id: ::uuid::Uuid,
        pub agent_name: ::std::string::String,
        pub assignment_id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub checkpoint_id: ::std::option::Option<::uuid::Uuid>,
        pub configuration: ::serde_json::Value,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub end: ::std::option::Option<AttemptEnd>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub end_reason: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ended_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        pub generation: i64,
        pub harness: HarnessKind,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub harness_version: ::std::option::Option<::std::string::String>,
        pub id: ::uuid::Uuid,
        pub inputs: ::std::vec::Vec<InputRef>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<::std::string::String>,
        pub node_id: ::uuid::Uuid,
        pub number: i64,
        pub progress: Progress,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub provider: ::std::option::Option<::std::string::String>,
        pub seat_id: ::uuid::Uuid,
        pub seat_name: ::std::string::String,
        pub session_id: ::uuid::Uuid,
        pub started_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub task_revision: i64,
        pub team_definition_revision: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<::serde_json::Value>,
    }
    impl ::std::convert::From<&Attempt> for Attempt {
        fn from(value: &Attempt) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "done",
    ///    "handoff",
    ///    "blocked",
    ///    "released",
    ///    "could_not_complete",
    ///    "cancelled",
    ///    "interrupted",
    ///    "errored",
    ///    "revoked"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum AttemptEnd {
        #[serde(rename = "done")]
        Done,
        #[serde(rename = "handoff")]
        Handoff,
        #[serde(rename = "blocked")]
        Blocked,
        #[serde(rename = "released")]
        Released,
        #[serde(rename = "could_not_complete")]
        CouldNotComplete,
        #[serde(rename = "cancelled")]
        Cancelled,
        #[serde(rename = "interrupted")]
        Interrupted,
        #[serde(rename = "errored")]
        Errored,
        #[serde(rename = "revoked")]
        Revoked,
    }
    impl ::std::convert::From<&Self> for AttemptEnd {
        fn from(value: &AttemptEnd) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for AttemptEnd {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Done => f.write_str("done"),
                Self::Handoff => f.write_str("handoff"),
                Self::Blocked => f.write_str("blocked"),
                Self::Released => f.write_str("released"),
                Self::CouldNotComplete => f.write_str("could_not_complete"),
                Self::Cancelled => f.write_str("cancelled"),
                Self::Interrupted => f.write_str("interrupted"),
                Self::Errored => f.write_str("errored"),
                Self::Revoked => f.write_str("revoked"),
            }
        }
    }
    impl ::std::str::FromStr for AttemptEnd {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "done" => Ok(Self::Done),
                "handoff" => Ok(Self::Handoff),
                "blocked" => Ok(Self::Blocked),
                "released" => Ok(Self::Released),
                "could_not_complete" => Ok(Self::CouldNotComplete),
                "cancelled" => Ok(Self::Cancelled),
                "interrupted" => Ok(Self::Interrupted),
                "errored" => Ok(Self::Errored),
                "revoked" => Ok(Self::Revoked),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for AttemptEnd {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for AttemptEnd {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for AttemptEnd {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Effective authority for one operation, with its limits and how to stop it.
    ///{
    ///  "description": "Effective authority for one operation, with its limits and how to stop it.",
    ///  "type": "object",
    ///  "required": [
    ///    "conditions",
    ///    "grant_ids",
    ///    "operation",
    ///    "reason",
    ///    "resources",
    ///    "result",
    ///    "stop"
    ///  ],
    ///  "properties": {
    ///    "account": {
    ///      "type": "string"
    ///    },
    ///    "conditions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "connection_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "expires_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "grant_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "remaining_uses": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "resources": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "result": {
    ///      "$ref": "#/components/schemas/AuthorityResult"
    ///    },
    ///    "stop": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Authority {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub account: ::std::option::Option<::std::string::String>,
        pub conditions: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub connection_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub expires_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub grant_ids: ::std::vec::Vec<::uuid::Uuid>,
        pub operation: ::std::string::String,
        pub reason: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remaining_uses: ::std::option::Option<i64>,
        pub resources: ::std::vec::Vec<::std::string::String>,
        pub result: AuthorityResult,
        pub stop: ::std::string::String,
    }
    impl ::std::convert::From<&Authority> for Authority {
        fn from(value: &Authority) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "permitted",
    ///    "decision_required",
    ///    "prohibited"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum AuthorityResult {
        #[serde(rename = "permitted")]
        Permitted,
        #[serde(rename = "decision_required")]
        DecisionRequired,
        #[serde(rename = "prohibited")]
        Prohibited,
    }
    impl ::std::convert::From<&Self> for AuthorityResult {
        fn from(value: &AuthorityResult) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for AuthorityResult {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Permitted => f.write_str("permitted"),
                Self::DecisionRequired => f.write_str("decision_required"),
                Self::Prohibited => f.write_str("prohibited"),
            }
        }
    }
    impl ::std::str::FromStr for AuthorityResult {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "permitted" => Ok(Self::Permitted),
                "decision_required" => Ok(Self::DecisionRequired),
                "prohibited" => Ok(Self::Prohibited),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for AuthorityResult {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for AuthorityResult {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for AuthorityResult {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "digest",
    ///    "size"
    ///  ],
    ///  "properties": {
    ///    "digest": {
    ///      "type": "string"
    ///    },
    ///    "size": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct BlobStored {
        pub digest: ::std::string::String,
        pub size: i64,
    }
    impl ::std::convert::From<&BlobStored> for BlobStored {
        fn from(value: &BlobStored) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "id",
    ///    "kind",
    ///    "next_step",
    ///    "resolver",
    ///    "since"
    ///  ],
    ///  "properties": {
    ///    "cleared_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/BlockerKind"
    ///    },
    ///    "next_step": {
    ///      "type": "string"
    ///    },
    ///    "reference_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "resolution": {
    ///      "type": "string"
    ///    },
    ///    "resolver": {
    ///      "type": "string"
    ///    },
    ///    "since": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Blocker {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub cleared_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub description: ::std::string::String,
        pub id: ::uuid::Uuid,
        pub kind: BlockerKind,
        pub next_step: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resolution: ::std::option::Option<::std::string::String>,
        pub resolver: ::std::string::String,
        pub since: ::chrono::DateTime<::chrono::offset::Utc>,
    }
    impl ::std::convert::From<&Blocker> for Blocker {
        fn from(value: &Blocker) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "next_step",
    ///    "resolver"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "type": "string"
    ///    },
    ///    "next_step": {
    ///      "type": "string"
    ///    },
    ///    "resolver": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct BlockerInput {
        pub description: ::std::string::String,
        pub next_step: ::std::string::String,
        pub resolver: ::std::string::String,
    }
    impl ::std::convert::From<&BlockerInput> for BlockerInput {
        fn from(value: &BlockerInput) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "decision",
    ///    "dependency",
    ///    "action",
    ///    "recovery_gap"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum BlockerKind {
        #[serde(rename = "decision")]
        Decision,
        #[serde(rename = "dependency")]
        Dependency,
        #[serde(rename = "action")]
        Action,
        #[serde(rename = "recovery_gap")]
        RecoveryGap,
    }
    impl ::std::convert::From<&Self> for BlockerKind {
        fn from(value: &BlockerKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for BlockerKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Decision => f.write_str("decision"),
                Self::Dependency => f.write_str("dependency"),
                Self::Action => f.write_str("action"),
                Self::RecoveryGap => f.write_str("recovery_gap"),
            }
        }
    }
    impl ::std::str::FromStr for BlockerKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "decision" => Ok(Self::Decision),
                "dependency" => Ok(Self::Dependency),
                "action" => Ok(Self::Action),
                "recovery_gap" => Ok(Self::RecoveryGap),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for BlockerKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for BlockerKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for BlockerKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "eligible",
    ///    "outcome"
    ///  ],
    ///  "properties": {
    ///    "eligible": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "outcome": {
    ///      "$ref": "#/components/schemas/CheckOutcome"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct BoardCheck {
        pub eligible: i64,
        pub outcome: CheckOutcome,
    }
    impl ::std::convert::From<&BoardCheck> for BoardCheck {
        fn from(value: &BoardCheck) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "progress",
    ///    "done",
    ///    "handoff",
    ///    "release",
    ///    "block",
    ///    "could_not_complete",
    ///    "answer"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum Change {
        #[serde(rename = "progress")]
        Progress,
        #[serde(rename = "done")]
        Done,
        #[serde(rename = "handoff")]
        Handoff,
        #[serde(rename = "release")]
        Release,
        #[serde(rename = "block")]
        Block,
        #[serde(rename = "could_not_complete")]
        CouldNotComplete,
        #[serde(rename = "answer")]
        Answer,
    }
    impl ::std::convert::From<&Self> for Change {
        fn from(value: &Change) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for Change {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Progress => f.write_str("progress"),
                Self::Done => f.write_str("done"),
                Self::Handoff => f.write_str("handoff"),
                Self::Release => f.write_str("release"),
                Self::Block => f.write_str("block"),
                Self::CouldNotComplete => f.write_str("could_not_complete"),
                Self::Answer => f.write_str("answer"),
            }
        }
    }
    impl ::std::str::FromStr for Change {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "progress" => Ok(Self::Progress),
                "done" => Ok(Self::Done),
                "handoff" => Ok(Self::Handoff),
                "release" => Ok(Self::Release),
                "block" => Ok(Self::Block),
                "could_not_complete" => Ok(Self::CouldNotComplete),
                "answer" => Ok(Self::Answer),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for Change {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for Change {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for Change {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    /**What a check that reached the board found. A check that never reached it
is a pending wake-up, not one of these.*/
    ///{
    ///  "description": "What a check that reached the board found. A check that never reached it\nis a pending wake-up, not one of these.",
    ///  "type": "string",
    ///  "enum": [
    ///    "idle",
    ///    "claimed",
    ///    "lost_race",
    ///    "not_eligible"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum CheckOutcome {
        #[serde(rename = "idle")]
        Idle,
        #[serde(rename = "claimed")]
        Claimed,
        #[serde(rename = "lost_race")]
        LostRace,
        #[serde(rename = "not_eligible")]
        NotEligible,
    }
    impl ::std::convert::From<&Self> for CheckOutcome {
        fn from(value: &CheckOutcome) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for CheckOutcome {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Idle => f.write_str("idle"),
                Self::Claimed => f.write_str("claimed"),
                Self::LostRace => f.write_str("lost_race"),
                Self::NotEligible => f.write_str("not_eligible"),
            }
        }
    }
    impl ::std::str::FromStr for CheckOutcome {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "idle" => Ok(Self::Idle),
                "claimed" => Ok(Self::Claimed),
                "lost_race" => Ok(Self::LostRace),
                "not_eligible" => Ok(Self::NotEligible),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for CheckOutcome {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for CheckOutcome {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for CheckOutcome {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "agent_id",
    ///    "attempt_id",
    ///    "completed_steps",
    ///    "created_at",
    ///    "evidence",
    ///    "files",
    ///    "generation",
    ///    "id",
    ///    "next_action",
    ///    "occurrence_id",
    ///    "open_decisions",
    ///    "pending_actions"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "attempt_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "completed_steps": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "evidence": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "files": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/CheckpointFile"
    ///      }
    ///    },
    ///    "generation": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "next_action": {
    ///      "type": "string"
    ///    },
    ///    "notes": {
    ///      "type": "string"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "open_decisions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "pending_actions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Checkpoint {
        pub agent_id: ::uuid::Uuid,
        pub attempt_id: ::uuid::Uuid,
        pub completed_steps: ::std::vec::Vec<::std::string::String>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        pub files: ::std::vec::Vec<CheckpointFile>,
        pub generation: i64,
        pub id: ::uuid::Uuid,
        pub next_action: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<::std::string::String>,
        pub occurrence_id: ::uuid::Uuid,
        pub open_decisions: ::std::vec::Vec<::uuid::Uuid>,
        pub pending_actions: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&Checkpoint> for Checkpoint {
        fn from(value: &Checkpoint) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Checkpoint"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct CheckpointCommitted {
        pub data: Checkpoint,
        pub reference: Reference,
    }
    impl ::std::convert::From<&CheckpointCommitted> for CheckpointCommitted {
        fn from(value: &CheckpointCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "digest",
    ///    "path",
    ///    "size"
    ///  ],
    ///  "properties": {
    ///    "digest": {
    ///      "type": "string"
    ///    },
    ///    "path": {
    ///      "type": "string"
    ///    },
    ///    "size": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct CheckpointFile {
        pub digest: ::std::string::String,
        pub path: ::std::string::String,
        pub size: i64,
    }
    impl ::std::convert::From<&CheckpointFile> for CheckpointFile {
        fn from(value: &CheckpointFile) -> Self {
            value.clone()
        }
    }
    ///One consequential routine choice.
    ///{
    ///  "description": "One consequential routine choice.",
    ///  "type": "object",
    ///  "required": [
    ///    "agent_id",
    ///    "agent_name",
    ///    "at",
    ///    "attempt_id",
    ///    "definition_revision",
    ///    "evidence",
    ///    "id",
    ///    "kind",
    ///    "occurrence_id",
    ///    "reason",
    ///    "subject"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "agent_name": {
    ///      "type": "string"
    ///    },
    ///    "assessment": {
    ///      "$ref": "#/components/schemas/AlignmentAssessment"
    ///    },
    ///    "at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "attempt_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "definition_revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "evidence": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "guidance": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/ChoiceKind"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "subject": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Choice {
        pub agent_id: ::uuid::Uuid,
        pub agent_name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub assessment: ::std::option::Option<AlignmentAssessment>,
        pub at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub attempt_id: ::uuid::Uuid,
        pub definition_revision: i64,
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub guidance: ::std::option::Option<::std::string::String>,
        pub id: ::uuid::Uuid,
        pub kind: ChoiceKind,
        pub occurrence_id: ::uuid::Uuid,
        pub reason: ::std::string::String,
        pub subject: ::std::string::String,
    }
    impl ::std::convert::From<&Choice> for Choice {
        fn from(value: &Choice) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Choice"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ChoiceCommitted {
        pub data: Choice,
        pub reference: Reference,
    }
    impl ::std::convert::From<&ChoiceCommitted> for ChoiceCommitted {
        fn from(value: &ChoiceCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "include",
    ///    "exclude",
    ///    "defer",
    ///    "escalate",
    ///    "other"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum ChoiceKind {
        #[serde(rename = "include")]
        Include,
        #[serde(rename = "exclude")]
        Exclude,
        #[serde(rename = "defer")]
        Defer,
        #[serde(rename = "escalate")]
        Escalate,
        #[serde(rename = "other")]
        Other,
    }
    impl ::std::convert::From<&Self> for ChoiceKind {
        fn from(value: &ChoiceKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for ChoiceKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Include => f.write_str("include"),
                Self::Exclude => f.write_str("exclude"),
                Self::Defer => f.write_str("defer"),
                Self::Escalate => f.write_str("escalate"),
                Self::Other => f.write_str("other"),
            }
        }
    }
    impl ::std::str::FromStr for ChoiceKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "include" => Ok(Self::Include),
                "exclude" => Ok(Self::Exclude),
                "defer" => Ok(Self::Defer),
                "escalate" => Ok(Self::Escalate),
                "other" => Ok(Self::Other),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ChoiceKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for ChoiceKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ChoiceKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Binds a write to a live claim. An obsolete binding is always rejected.
    ///{
    ///  "description": "Binds a write to a live claim. An obsolete binding is always rejected.",
    ///  "type": "object",
    ///  "required": [
    ///    "attempt_id",
    ///    "generation",
    ///    "occurrence_id"
    ///  ],
    ///  "properties": {
    ///    "attempt_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "generation": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Claim {
        pub attempt_id: ::uuid::Uuid,
        pub generation: i64,
        pub occurrence_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&Claim> for Claim {
        fn from(value: &Claim) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "lease_expires_at",
    ///    "live",
    ///    "revision"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "lease_expires_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "live": {
    ///      "description": "False when this repeats an earlier win. A replay never renews the lease.",
    ///      "type": "boolean"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ClaimGranted {
        pub claim: Claim,
        pub lease_expires_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///False when this repeats an earlier win. A replay never renews the lease.
        pub live: bool,
        pub revision: i64,
    }
    impl ::std::convert::From<&ClaimGranted> for ClaimGranted {
        fn from(value: &ClaimGranted) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/ClaimGranted"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ClaimGrantedCommitted {
        pub data: ClaimGranted,
        pub reference: Reference,
    }
    impl ::std::convert::From<&ClaimGrantedCommitted> for ClaimGrantedCommitted {
        fn from(value: &ClaimGrantedCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "execution",
    ///    "expected_revision",
    ///    "occurrence_id"
    ///  ],
    ///  "properties": {
    ///    "execution": {
    ///      "$ref": "#/components/schemas/Execution"
    ///    },
    ///    "expected_revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct ClaimTask {
        pub execution: Execution,
        pub expected_revision: i64,
        pub occurrence_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&ClaimTask> for ClaimTask {
        fn from(value: &ClaimTask) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "guidance"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "guidance": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct CoachReport {
        pub claim: Claim,
        pub guidance: ::std::string::String,
    }
    impl ::std::convert::From<&CoachReport> for CoachReport {
        fn from(value: &CoachReport) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "capabilities"
    ///  ],
    ///  "properties": {
    ///    "capabilities": {
    ///      "$ref": "#/components/schemas/NodeCapabilities"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct ConnectNode {
        pub capabilities: NodeCapabilities,
    }
    impl ::std::convert::From<&ConnectNode> for ConnectNode {
        fn from(value: &ConnectNode) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "judgment",
    ///    "key",
    ///    "text"
    ///  ],
    ///  "properties": {
    ///    "independent": {
    ///      "description": "Only a reviewer who did not contribute to the work may settle this.",
    ///      "default": false,
    ///      "type": "boolean"
    ///    },
    ///    "judgment": {
    ///      "$ref": "#/components/schemas/Judgment"
    ///    },
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "required": {
    ///      "default": true,
    ///      "type": "boolean"
    ///    },
    ///    "text": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Criterion {
        ///Only a reviewer who did not contribute to the work may settle this.
        #[serde(default)]
        pub independent: bool,
        pub judgment: Judgment,
        pub key: ::std::string::String,
        #[serde(default = "defaults::default_bool::<true>")]
        pub required: bool,
        pub text: ::std::string::String,
    }
    impl ::std::convert::From<&Criterion> for Criterion {
        fn from(value: &Criterion) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "criterion",
    ///    "reason",
    ///    "result"
    ///  ],
    ///  "properties": {
    ///    "criterion": {
    ///      "type": "string"
    ///    },
    ///    "evidence": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "result": {
    ///      "$ref": "#/components/schemas/VerdictKind"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct CriterionResult {
        pub criterion: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        pub reason: ::std::string::String,
        pub result: VerdictKind,
    }
    impl ::std::convert::From<&CriterionResult> for CriterionResult {
        fn from(value: &CriterionResult) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "at",
    ///    "by",
    ///    "choice",
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "approval_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "by": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "choice": {
    ///      "type": "string"
    ///    },
    ///    "delivered_at": {
    ///      "description": "Observation that the eligible worker received the answer.",
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "delivered_to": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "text": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Decision {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub approval_id: ::std::option::Option<::uuid::Uuid>,
        pub at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub by: Actor,
        pub choice: ::std::string::String,
        ///Observation that the eligible worker received the answer.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivered_at: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivered_to: ::std::option::Option<Actor>,
        pub id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reason: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub text: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&Decision> for Decision {
        fn from(value: &Decision) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "label"
    ///  ],
    ///  "properties": {
    ///    "approves": {
    ///      "description": "Choosing this approves the exact material shown, once.",
    ///      "default": false,
    ///      "type": "boolean"
    ///    },
    ///    "consequence": {
    ///      "type": "string"
    ///    },
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "label": {
    ///      "type": "string"
    ///    },
    ///    "withdraws": {
    ///      "description": "Choosing this stops the work.",
    ///      "default": false,
    ///      "type": "boolean"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct DecisionOption {
        ///Choosing this approves the exact material shown, once.
        #[serde(default)]
        pub approves: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub consequence: ::std::option::Option<::std::string::String>,
        pub key: ::std::string::String,
        pub label: ::std::string::String,
        ///Choosing this stops the work.
        #[serde(default)]
        pub withdraws: bool,
    }
    impl ::std::convert::From<&DecisionOption> for DecisionOption {
        fn from(value: &DecisionOption) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "can_answer",
    ///    "consequences",
    ///    "created_at",
    ///    "evidence",
    ///    "id",
    ///    "kind",
    ///    "options",
    ///    "question",
    ///    "requested_by",
    ///    "revision",
    ///    "route",
    ///    "routes",
    ///    "status",
    ///    "team_id",
    ///    "team_name",
    ///    "workspace_id"
    ///  ],
    ///  "properties": {
    ///    "answer": {
    ///      "$ref": "#/components/schemas/Decision"
    ///    },
    ///    "approval": {
    ///      "$ref": "#/components/schemas/ApprovalPreview"
    ///    },
    ///    "can_answer": {
    ///      "description": "Whether the person reading this may answer it now.",
    ///      "type": "boolean"
    ///    },
    ///    "consequences": {
    ///      "type": "string"
    ///    },
    ///    "context": {
    ///      "type": "string"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "evidence": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/RequestKind"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "options": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/DecisionOption"
    ///      }
    ///    },
    ///    "question": {
    ///      "type": "string"
    ///    },
    ///    "requested_by": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "route": {
    ///      "$ref": "#/components/schemas/Route"
    ///    },
    ///    "routes": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Route"
    ///      }
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/RequestStatus"
    ///    },
    ///    "supersedes_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "task_title": {
    ///      "type": "string"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_name": {
    ///      "type": "string"
    ///    },
    ///    "workspace_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct DecisionRequest {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub answer: ::std::option::Option<Decision>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub approval: ::std::option::Option<ApprovalPreview>,
        ///Whether the person reading this may answer it now.
        pub can_answer: bool,
        pub consequences: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context: ::std::option::Option<::std::string::String>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        pub id: ::uuid::Uuid,
        pub kind: RequestKind,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub occurrence_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub operation: ::std::option::Option<::std::string::String>,
        pub options: ::std::vec::Vec<DecisionOption>,
        pub question: ::std::string::String,
        pub requested_by: Actor,
        pub revision: i64,
        pub route: Route,
        pub routes: ::std::vec::Vec<Route>,
        pub status: RequestStatus,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub supersedes_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub task_title: ::std::option::Option<::std::string::String>,
        pub team_id: ::uuid::Uuid,
        pub team_name: ::std::string::String,
        pub workspace_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&DecisionRequest> for DecisionRequest {
        fn from(value: &DecisionRequest) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/DecisionRequest"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct DecisionRequestCommitted {
        pub data: DecisionRequest,
        pub reference: Reference,
    }
    impl ::std::convert::From<&DecisionRequestCommitted> for DecisionRequestCommitted {
        fn from(value: &DecisionRequestCommitted) -> Self {
            value.clone()
        }
    }
    /**Result of asking to dispatch. `permit` is present only for the one caller
whose commitment made the effect possible. It is never returned again.*/
    ///{
    ///  "description": "Result of asking to dispatch. `permit` is present only for the one caller\nwhose commitment made the effect possible. It is never returned again.",
    ///  "type": "object",
    ///  "required": [
    ///    "action"
    ///  ],
    ///  "properties": {
    ///    "action": {
    ///      "$ref": "#/components/schemas/ExternalAction"
    ///    },
    ///    "permit": {
    ///      "$ref": "#/components/schemas/Permit"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Dispatch {
        pub action: ExternalAction,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub permit: ::std::option::Option<Permit>,
    }
    impl ::std::convert::From<&Dispatch> for Dispatch {
        fn from(value: &Dispatch) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "material_version_id",
    ///    "operation"
    ///  ],
    ///  "properties": {
    ///    "attachments": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "material_version_id": {
    ///      "description": "Published version holding the exact outgoing material.",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct DispatchAction {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub attachments: ::std::vec::Vec<::uuid::Uuid>,
        pub claim: Claim,
        ///Published version holding the exact outgoing material.
        pub material_version_id: ::uuid::Uuid,
        pub operation: ::std::string::String,
    }
    impl ::std::convert::From<&DispatchAction> for DispatchAction {
        fn from(value: &DispatchAction) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Dispatch"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct DispatchCommitted {
        pub data: Dispatch,
        pub reference: Reference,
    }
    impl ::std::convert::From<&DispatchCommitted> for DispatchCommitted {
        fn from(value: &DispatchCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "reason"
    ///  ],
    ///  "properties": {
    ///    "model": {
    ///      "description": "Model version that actually answered.",
    ///      "type": "string"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "usage": {
    ///      "description": "What the harness measured, known only once it stopped."
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct EndSession {
        ///Model version that actually answered.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<::std::string::String>,
        pub reason: ::std::string::String,
        ///What the harness measured, known only once it stopped.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<::serde_json::Value>,
    }
    impl ::std::convert::From<&EndSession> for EndSession {
        fn from(value: &EndSession) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "configuration": {
    ///      "default": {},
    ///      "type": "object",
    ///      "additionalProperties": true
    ///    },
    ///    "harness_version": {
    ///      "type": "string"
    ///    },
    ///    "model": {
    ///      "type": "string"
    ///    },
    ///    "provider": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Execution {
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub configuration: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub harness_version: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub provider: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&Execution> for Execution {
        fn from(value: &Execution) -> Self {
            value.clone()
        }
    }
    impl ::std::default::Default for Execution {
        fn default() -> Self {
            Self {
                configuration: Default::default(),
                harness_version: Default::default(),
                model: Default::default(),
                provider: Default::default(),
            }
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "calls",
    ///    "created_at",
    ///    "destination",
    ///    "id",
    ///    "next_step",
    ///    "observations",
    ///    "occurrence_id",
    ///    "operation",
    ///    "resolver",
    ///    "revision",
    ///    "status",
    ///    "subject",
    ///    "team_id"
    ///  ],
    ///  "properties": {
    ///    "calls": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ActionCall"
    ///      }
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "destination": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "next_step": {
    ///      "type": "string"
    ///    },
    ///    "observations": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Observation"
    ///      }
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "recovered_calls": {
    ///      "description": "Commitments recovered from the independent journal after a rollback.\nUse the highest number across both lists when looking for a receipt.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/RecoveredCall"
    ///      }
    ///    },
    ///    "resolver": {
    ///      "type": "string"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/ActionStatus"
    ///    },
    ///    "subject": {
    ///      "type": "string"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ExternalAction {
        pub calls: ::std::vec::Vec<ActionCall>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub destination: ::std::string::String,
        pub id: ::uuid::Uuid,
        pub next_step: ::std::string::String,
        pub observations: ::std::vec::Vec<Observation>,
        pub occurrence_id: ::uuid::Uuid,
        pub operation: ::std::string::String,
        /**Commitments recovered from the independent journal after a rollback.
Use the highest number across both lists when looking for a receipt.*/
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub recovered_calls: ::std::vec::Vec<RecoveredCall>,
        pub resolver: ::std::string::String,
        pub revision: i64,
        pub status: ActionStatus,
        pub subject: ::std::string::String,
        pub team_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&ExternalAction> for ExternalAction {
        fn from(value: &ExternalAction) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/ExternalAction"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ExternalActionCommitted {
        pub data: ExternalAction,
        pub reference: Reference,
    }
    impl ::std::convert::From<&ExternalActionCommitted> for ExternalActionCommitted {
        fn from(value: &ExternalActionCommitted) -> Self {
            value.clone()
        }
    }
    /**One page of an authorized collection. An empty `items` with `complete: true`
is a real empty result. Unavailable data is reported as a problem instead.*/
    ///{
    ///  "description": "One page of an authorized collection. An empty `items` with `complete: true`\nis a real empty result. Unavailable data is reported as a problem instead.",
    ///  "type": "object",
    ///  "required": [
    ///    "complete",
    ///    "items"
    ///  ],
    ///  "properties": {
    ///    "complete": {
    ///      "type": "boolean"
    ///    },
    ///    "items": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ExternalAction"
    ///      }
    ///    },
    ///    "next_cursor": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ExternalActionPage {
        pub complete: bool,
        pub items: ::std::vec::Vec<ExternalAction>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_cursor: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&ExternalActionPage> for ExternalActionPage {
        fn from(value: &ExternalActionPage) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "detail",
    ///    "interrupted"
    ///  ],
    ///  "properties": {
    ///    "detail": {
    ///      "type": "string"
    ///    },
    ///    "interrupted": {
    ///      "description": "The harness or node failed, as opposed to the work being impossible.",
    ///      "type": "boolean"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct FailureInput {
        pub detail: ::std::string::String,
        ///The harness or node failed, as opposed to the work being impossible.
        pub interrupted: bool,
    }
    impl ::std::convert::From<&FailureInput> for FailureInput {
        fn from(value: &FailureInput) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "kind",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "description": "Stable identity. Renaming a field keeps its key.",
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/FieldType"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "options": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "protected": {
    ///      "description": "Set by a template. Cannot be removed, retyped or made optional.",
    ///      "default": false,
    ///      "type": "boolean"
    ///    },
    ///    "required": {
    ///      "default": false,
    ///      "type": "boolean"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Field {
        ///Stable identity. Renaming a field keeps its key.
        pub key: ::std::string::String,
        pub kind: FieldType,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub options: ::std::vec::Vec<::std::string::String>,
        ///Set by a template. Cannot be removed, retyped or made optional.
        #[serde(default)]
        pub protected: bool,
        #[serde(default)]
        pub required: bool,
    }
    impl ::std::convert::From<&Field> for Field {
        fn from(value: &Field) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "text",
    ///    "number",
    ///    "boolean",
    ///    "date",
    ///    "choice",
    ///    "artifact"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum FieldType {
        #[serde(rename = "text")]
        Text,
        #[serde(rename = "number")]
        Number,
        #[serde(rename = "boolean")]
        Boolean,
        #[serde(rename = "date")]
        Date,
        #[serde(rename = "choice")]
        Choice,
        #[serde(rename = "artifact")]
        Artifact,
    }
    impl ::std::convert::From<&Self> for FieldType {
        fn from(value: &FieldType) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for FieldType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Text => f.write_str("text"),
                Self::Number => f.write_str("number"),
                Self::Boolean => f.write_str("boolean"),
                Self::Date => f.write_str("date"),
                Self::Choice => f.write_str("choice"),
                Self::Artifact => f.write_str("artifact"),
            }
        }
    }
    impl ::std::str::FromStr for FieldType {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "text" => Ok(Self::Text),
                "number" => Ok(Self::Number),
                "boolean" => Ok(Self::Boolean),
                "date" => Ok(Self::Date),
                "choice" => Ok(Self::Choice),
                "artifact" => Ok(Self::Artifact),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for FieldType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for FieldType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for FieldType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "harness",
    ///    "ready",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "detail": {
    ///      "description": "Why the harness cannot run here, such as a missing sign-in.",
    ///      "type": "string"
    ///    },
    ///    "harness": {
    ///      "$ref": "#/components/schemas/HarnessKind"
    ///    },
    ///    "models": {
    ///      "description": "A node must advertise the requested model and any reasoning effort for this harness.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ModelCapability"
    ///      }
    ///    },
    ///    "ready": {
    ///      "type": "boolean"
    ///    },
    ///    "version": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct HarnessCapability {
        ///Why the harness cannot run here, such as a missing sign-in.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub detail: ::std::option::Option<::std::string::String>,
        pub harness: HarnessKind,
        ///A node must advertise the requested model and any reasoning effort for this harness.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub models: ::std::vec::Vec<ModelCapability>,
        pub ready: bool,
        pub version: ::std::string::String,
    }
    impl ::std::convert::From<&HarnessCapability> for HarnessCapability {
        fn from(value: &HarnessCapability) -> Self {
            value.clone()
        }
    }
    ///The software that supplies model context and mediates tool use.
    ///{
    ///  "description": "The software that supplies model context and mediates tool use.",
    ///  "type": "string",
    ///  "enum": [
    ///    "simulated",
    ///    "codex",
    ///    "claude_code",
    ///    "opencode",
    ///    "awf808_native",
    ///    "antigravity",
    ///    "github_copilot",
    ///    "cursor",
    ///    "pi",
    ///    "hermes",
    ///    "openclaw"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum HarnessKind {
        #[serde(rename = "simulated")]
        Simulated,
        #[serde(rename = "codex")]
        Codex,
        #[serde(rename = "claude_code")]
        ClaudeCode,
        #[serde(rename = "opencode")]
        Opencode,
        #[serde(rename = "awf808_native")]
        Awf808Native,
        #[serde(rename = "antigravity")]
        Antigravity,
        #[serde(rename = "github_copilot")]
        GithubCopilot,
        #[serde(rename = "cursor")]
        Cursor,
        #[serde(rename = "pi")]
        Pi,
        #[serde(rename = "hermes")]
        Hermes,
        #[serde(rename = "openclaw")]
        Openclaw,
    }
    impl ::std::convert::From<&Self> for HarnessKind {
        fn from(value: &HarnessKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for HarnessKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Simulated => f.write_str("simulated"),
                Self::Codex => f.write_str("codex"),
                Self::ClaudeCode => f.write_str("claude_code"),
                Self::Opencode => f.write_str("opencode"),
                Self::Awf808Native => f.write_str("awf808_native"),
                Self::Antigravity => f.write_str("antigravity"),
                Self::GithubCopilot => f.write_str("github_copilot"),
                Self::Cursor => f.write_str("cursor"),
                Self::Pi => f.write_str("pi"),
                Self::Hermes => f.write_str("hermes"),
                Self::Openclaw => f.write_str("openclaw"),
            }
        }
    }
    impl ::std::str::FromStr for HarnessKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "simulated" => Ok(Self::Simulated),
                "codex" => Ok(Self::Codex),
                "claude_code" => Ok(Self::ClaudeCode),
                "opencode" => Ok(Self::Opencode),
                "awf808_native" => Ok(Self::Awf808Native),
                "antigravity" => Ok(Self::Antigravity),
                "github_copilot" => Ok(Self::GithubCopilot),
                "cursor" => Ok(Self::Cursor),
                "pi" => Ok(Self::Pi),
                "hermes" => Ok(Self::Hermes),
                "openclaw" => Ok(Self::Openclaw),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for HarnessKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for HarnessKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for HarnessKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///An exact input version. Changing the current file never changes this reference.
    ///{
    ///  "description": "An exact input version. Changing the current file never changes this reference.",
    ///  "type": "object",
    ///  "required": [
    ///    "name",
    ///    "version_id"
    ///  ],
    ///  "properties": {
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct InputRef {
        pub name: ::std::string::String,
        pub version_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&InputRef> for InputRef {
        fn from(value: &InputRef) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "name",
    ///    "passed"
    ///  ],
    ///  "properties": {
    ///    "detail": {
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "passed": {
    ///      "type": "boolean"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct IsolationCheck {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub detail: ::std::option::Option<::std::string::String>,
        pub name: ::std::string::String,
        pub passed: bool,
    }
    impl ::std::convert::From<&IsolationCheck> for IsolationCheck {
        fn from(value: &IsolationCheck) -> Self {
            value.clone()
        }
    }
    ///Result of the node's own attempts to cross its isolation boundary.
    ///{
    ///  "description": "Result of the node's own attempts to cross its isolation boundary.",
    ///  "type": "object",
    ///  "required": [
    ///    "checks",
    ///    "enforced",
    ///    "mechanism"
    ///  ],
    ///  "properties": {
    ///    "checks": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/IsolationCheck"
    ///      }
    ///    },
    ///    "enforced": {
    ///      "type": "boolean"
    ///    },
    ///    "mechanism": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct IsolationReport {
        pub checks: ::std::vec::Vec<IsolationCheck>,
        pub enforced: bool,
        pub mechanism: ::std::string::String,
    }
    impl ::std::convert::From<&IsolationReport> for IsolationReport {
        fn from(value: &IsolationReport) -> Self {
            value.clone()
        }
    }
    ///How a criterion is judged.
    ///{
    ///  "description": "How a criterion is judged.",
    ///  "type": "string",
    ///  "enum": [
    ///    "check",
    ///    "supervisor"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum Judgment {
        #[serde(rename = "check")]
        Check,
        #[serde(rename = "supervisor")]
        Supervisor,
    }
    impl ::std::convert::From<&Self> for Judgment {
        fn from(value: &Judgment) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for Judgment {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Check => f.write_str("check"),
                Self::Supervisor => f.write_str("supervisor"),
            }
        }
    }
    impl ::std::str::FromStr for Judgment {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "check" => Ok(Self::Check),
                "supervisor" => Ok(Self::Supervisor),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for Judgment {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for Judgment {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for Judgment {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    /**Instruction to open one session. The credential is scoped to the
assignment that holds the seat now and to this node.*/
    ///{
    ///  "description": "Instruction to open one session. The credential is scoped to the\nassignment that holds the seat now and to this node.",
    ///  "type": "object",
    ///  "required": [
    ///    "agent_id",
    ///    "agent_name",
    ///    "credential",
    ///    "expires_at",
    ///    "harness",
    ///    "seat_id",
    ///    "seat_name",
    ///    "session_id",
    ///    "team_id",
    ///    "team_name",
    ///    "trigger"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "agent_name": {
    ///      "type": "string"
    ///    },
    ///    "credential": {
    ///      "type": "string"
    ///    },
    ///    "expires_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "harness": {
    ///      "$ref": "#/components/schemas/HarnessKind"
    ///    },
    ///    "model": {
    ///      "type": "string"
    ///    },
    ///    "reasoning_effort": {
    ///      "type": "string"
    ///    },
    ///    "seat_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "seat_name": {
    ///      "type": "string"
    ///    },
    ///    "session_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_name": {
    ///      "type": "string"
    ///    },
    ///    "trigger": {
    ///      "$ref": "#/components/schemas/WakeTrigger"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Launch {
        pub agent_id: ::uuid::Uuid,
        pub agent_name: ::std::string::String,
        pub credential: ::std::string::String,
        pub expires_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub harness: HarnessKind,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reasoning_effort: ::std::option::Option<::std::string::String>,
        pub seat_id: ::uuid::Uuid,
        pub seat_name: ::std::string::String,
        pub session_id: ::uuid::Uuid,
        pub team_id: ::uuid::Uuid,
        pub team_name: ::std::string::String,
        pub trigger: WakeTrigger,
    }
    impl ::std::convert::From<&Launch> for Launch {
        fn from(value: &Launch) -> Self {
            value.clone()
        }
    }
    ///Private guidance for one agent, derived from new human feedback.
    ///{
    ///  "description": "Private guidance for one agent, derived from new human feedback.",
    ///  "type": "object",
    ///  "required": [
    ///    "agent_id",
    ///    "alignment",
    ///    "assessment_id",
    ///    "at",
    ///    "choice_id",
    ///    "guidance",
    ///    "id",
    ///    "team_id"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "alignment": {
    ///      "$ref": "#/components/schemas/Alignment"
    ///    },
    ///    "assessment_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "choice_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "correction": {
    ///      "type": "string"
    ///    },
    ///    "guidance": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct LearningReport {
        pub agent_id: ::uuid::Uuid,
        pub alignment: Alignment,
        pub assessment_id: ::uuid::Uuid,
        pub at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub choice_id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub correction: ::std::option::Option<::std::string::String>,
        pub guidance: ::std::string::String,
        pub id: ::uuid::Uuid,
        pub team_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&LearningReport> for LearningReport {
        fn from(value: &LearningReport) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/LearningReport"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct LearningReportCommitted {
        pub data: LearningReport,
        pub reference: Reference,
    }
    impl ::std::convert::From<&LearningReportCommitted> for LearningReportCommitted {
        fn from(value: &LearningReportCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "lease_expires_at"
    ///  ],
    ///  "properties": {
    ///    "lease_expires_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct LeaseRenewed {
        pub lease_expires_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }
    impl ::std::convert::From<&LeaseRenewed> for LeaseRenewed {
        fn from(value: &LeaseRenewed) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "occurrence_id",
    ///    "state",
    ///    "task_id"
    ///  ],
    ///  "properties": {
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "state": {
    ///      "$ref": "#/components/schemas/OccurrenceState"
    ///    },
    ///    "task_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ManagementRequest {
        pub occurrence_id: ::uuid::Uuid,
        pub state: OccurrenceState,
        pub task_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&ManagementRequest> for ManagementRequest {
        fn from(value: &ManagementRequest) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/ManagementRequest"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ManagementRequestCommitted {
        pub data: ManagementRequest,
        pub reference: Reference,
    }
    impl ::std::convert::From<&ManagementRequestCommitted>
    for ManagementRequestCommitted {
        fn from(value: &ManagementRequestCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "content",
    ///    "created_at",
    ///    "id",
    ///    "kind",
    ///    "sources"
    ///  ],
    ///  "properties": {
    ///    "content": {
    ///      "type": "string"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/MemoryKind"
    ///    },
    ///    "sources": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Memory {
        pub content: ::std::string::String,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub id: ::uuid::Uuid,
        pub kind: MemoryKind,
        pub sources: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&Memory> for Memory {
        fn from(value: &Memory) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Memory"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct MemoryCommitted {
        pub data: Memory,
        pub reference: Reference,
    }
    impl ::std::convert::From<&MemoryCommitted> for MemoryCommitted {
        fn from(value: &MemoryCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "fact",
    ///    "decision",
    ///    "procedure"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum MemoryKind {
        #[serde(rename = "fact")]
        Fact,
        #[serde(rename = "decision")]
        Decision,
        #[serde(rename = "procedure")]
        Procedure,
    }
    impl ::std::convert::From<&Self> for MemoryKind {
        fn from(value: &MemoryKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for MemoryKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Fact => f.write_str("fact"),
                Self::Decision => f.write_str("decision"),
                Self::Procedure => f.write_str("procedure"),
            }
        }
    }
    impl ::std::str::FromStr for MemoryKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "fact" => Ok(Self::Fact),
                "decision" => Ok(Self::Decision),
                "procedure" => Ok(Self::Procedure),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for MemoryKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for MemoryKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for MemoryKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///A model the signed-in harness can select without provider fallback.
    ///{
    ///  "description": "A model the signed-in harness can select without provider fallback.",
    ///  "type": "object",
    ///  "required": [
    ///    "efforts",
    ///    "is_default",
    ///    "model"
    ///  ],
    ///  "properties": {
    ///    "efforts": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "is_default": {
    ///      "type": "boolean"
    ///    },
    ///    "model": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct ModelCapability {
        pub efforts: ::std::vec::Vec<::std::string::String>,
        pub is_default: bool,
        pub model: ::std::string::String,
    }
    impl ::std::convert::From<&ModelCapability> for ModelCapability {
        fn from(value: &ModelCapability) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "active_sessions",
    ///    "all_teams",
    ///    "capacity",
    ///    "id",
    ///    "machine",
    ///    "name",
    ///    "online",
    ///    "revision",
    ///    "status",
    ///    "team_ids",
    ///    "workspace_id"
    ///  ],
    ///  "properties": {
    ///    "active_sessions": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "all_teams": {
    ///      "type": "boolean"
    ///    },
    ///    "capabilities": {
    ///      "$ref": "#/components/schemas/NodeCapabilities"
    ///    },
    ///    "capacity": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "last_seen_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "machine": {
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "online": {
    ///      "type": "boolean"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/NodeStatus"
    ///    },
    ///    "team_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "workspace_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Node {
        pub active_sessions: i64,
        pub all_teams: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub capabilities: ::std::option::Option<NodeCapabilities>,
        pub capacity: i64,
        pub id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_seen_at: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        pub machine: ::std::string::String,
        pub name: ::std::string::String,
        pub online: bool,
        pub revision: i64,
        pub status: NodeStatus,
        pub team_ids: ::std::vec::Vec<::uuid::Uuid>,
        pub workspace_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&Node> for Node {
        fn from(value: &Node) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "adapters",
    ///    "arch",
    ///    "capacity",
    ///    "harnesses",
    ///    "interface_version",
    ///    "isolation",
    ///    "os",
    ///    "runtime_version"
    ///  ],
    ///  "properties": {
    ///    "adapters": {
    ///      "description": "Tool adapters this node can run.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "arch": {
    ///      "type": "string"
    ///    },
    ///    "capacity": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "harnesses": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/HarnessCapability"
    ///      }
    ///    },
    ///    "interface_version": {
    ///      "type": "string"
    ///    },
    ///    "isolation": {
    ///      "$ref": "#/components/schemas/IsolationReport"
    ///    },
    ///    "os": {
    ///      "type": "string"
    ///    },
    ///    "runtime_version": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct NodeCapabilities {
        ///Tool adapters this node can run.
        pub adapters: ::std::vec::Vec<::std::string::String>,
        pub arch: ::std::string::String,
        pub capacity: i64,
        pub harnesses: ::std::vec::Vec<HarnessCapability>,
        pub interface_version: ::std::string::String,
        pub isolation: IsolationReport,
        pub os: ::std::string::String,
        pub runtime_version: ::std::string::String,
    }
    impl ::std::convert::From<&NodeCapabilities> for NodeCapabilities {
        fn from(value: &NodeCapabilities) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "active",
    ///    "revoked"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum NodeStatus {
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "revoked")]
        Revoked,
    }
    impl ::std::convert::From<&Self> for NodeStatus {
        fn from(value: &NodeStatus) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for NodeStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Active => f.write_str("active"),
                Self::Revoked => f.write_str("revoked"),
            }
        }
    }
    impl ::std::str::FromStr for NodeStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "active" => Ok(Self::Active),
                "revoked" => Ok(Self::Revoked),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for NodeStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for NodeStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for NodeStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "at",
    ///    "conclusive",
    ///    "id",
    ///    "matched",
    ///    "mismatches",
    ///    "observer",
    ///    "reference",
    ///    "result",
    ///    "source"
    ///  ],
    ///  "properties": {
    ///    "at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "conclusive": {
    ///      "type": "boolean"
    ///    },
    ///    "evidence_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "matched": {
    ///      "type": "boolean"
    ///    },
    ///    "mismatches": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "observer": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "reference": {
    ///      "type": "string"
    ///    },
    ///    "result": {
    ///      "$ref": "#/components/schemas/ObservationResult"
    ///    },
    ///    "source": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Observation {
        pub at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub conclusive: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub evidence_version_id: ::std::option::Option<::uuid::Uuid>,
        pub id: ::uuid::Uuid,
        pub matched: bool,
        pub mismatches: ::std::vec::Vec<::std::string::String>,
        pub observer: Actor,
        pub reference: ::std::string::String,
        pub result: ObservationResult,
        pub source: ::std::string::String,
    }
    impl ::std::convert::From<&Observation> for Observation {
        fn from(value: &Observation) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "present",
    ///    "absent",
    ///    "unclear"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum ObservationResult {
        #[serde(rename = "present")]
        Present,
        #[serde(rename = "absent")]
        Absent,
        #[serde(rename = "unclear")]
        Unclear,
    }
    impl ::std::convert::From<&Self> for ObservationResult {
        fn from(value: &ObservationResult) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for ObservationResult {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Present => f.write_str("present"),
                Self::Absent => f.write_str("absent"),
                Self::Unclear => f.write_str("unclear"),
            }
        }
    }
    impl ::std::str::FromStr for ObservationResult {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "present" => Ok(Self::Present),
                "absent" => Ok(Self::Absent),
                "unclear" => Ok(Self::Unclear),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ObservationResult {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for ObservationResult {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ObservationResult {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Everything a reader needs to reconstruct one obligation.
    ///{
    ///  "description": "Everything a reader needs to reconstruct one obligation.",
    ///  "type": "object",
    ///  "required": [
    ///    "actions",
    ///    "artifacts",
    ///    "attempts",
    ///    "blockers",
    ///    "choices",
    ///    "created_at",
    ///    "created_late",
    ///    "decisions",
    ///    "generation",
    ///    "shared",
    ///    "summary",
    ///    "task",
    ///    "transitions",
    ///    "verdicts"
    ///  ],
    ///  "properties": {
    ///    "actions": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ExternalAction"
    ///      }
    ///    },
    ///    "artifacts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ArtifactVersion"
    ///      }
    ///    },
    ///    "attempts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Attempt"
    ///      }
    ///    },
    ///    "blockers": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Blocker"
    ///      }
    ///    },
    ///    "choices": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Choice"
    ///      }
    ///    },
    ///    "closed_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "created_late": {
    ///      "description": "The occurrence was recorded after its due time, for example after downtime.",
    ///      "type": "boolean"
    ///    },
    ///    "current_attempt_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "decisions": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/DecisionRequest"
    ///      }
    ///    },
    ///    "generation": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "lease_expires_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "outcome": {
    ///      "$ref": "#/components/schemas/Outcome"
    ///    },
    ///    "shared": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ResolvedInput"
    ///      }
    ///    },
    ///    "summary": {
    ///      "$ref": "#/components/schemas/OccurrenceSummary"
    ///    },
    ///    "task": {
    ///      "$ref": "#/components/schemas/Task"
    ///    },
    ///    "transitions": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Transition"
    ///      }
    ///    },
    ///    "verdicts": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Verdict"
    ///      }
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Occurrence {
        pub actions: ::std::vec::Vec<ExternalAction>,
        pub artifacts: ::std::vec::Vec<ArtifactVersion>,
        pub attempts: ::std::vec::Vec<Attempt>,
        pub blockers: ::std::vec::Vec<Blocker>,
        pub choices: ::std::vec::Vec<Choice>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub closed_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The occurrence was recorded after its due time, for example after downtime.
        pub created_late: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub current_attempt_id: ::std::option::Option<::uuid::Uuid>,
        pub decisions: ::std::vec::Vec<DecisionRequest>,
        pub generation: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub lease_expires_at: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub outcome: ::std::option::Option<Outcome>,
        pub shared: ::std::vec::Vec<ResolvedInput>,
        pub summary: OccurrenceSummary,
        pub task: Task,
        pub transitions: ::std::vec::Vec<Transition>,
        pub verdicts: ::std::vec::Vec<Verdict>,
    }
    impl ::std::convert::From<&Occurrence> for Occurrence {
        fn from(value: &Occurrence) -> Self {
            value.clone()
        }
    }
    ///Occurrence lifecycle. Labels shown to people live in the clients.
    ///{
    ///  "description": "Occurrence lifecycle. Labels shown to people live in the clients.",
    ///  "type": "string",
    ///  "enum": [
    ///    "ready",
    ///    "in_progress",
    ///    "waiting",
    ///    "done",
    ///    "cancelled",
    ///    "could_not_complete"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum OccurrenceState {
        #[serde(rename = "ready")]
        Ready,
        #[serde(rename = "in_progress")]
        InProgress,
        #[serde(rename = "waiting")]
        Waiting,
        #[serde(rename = "done")]
        Done,
        #[serde(rename = "cancelled")]
        Cancelled,
        #[serde(rename = "could_not_complete")]
        CouldNotComplete,
    }
    impl ::std::convert::From<&Self> for OccurrenceState {
        fn from(value: &OccurrenceState) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for OccurrenceState {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Ready => f.write_str("ready"),
                Self::InProgress => f.write_str("in_progress"),
                Self::Waiting => f.write_str("waiting"),
                Self::Done => f.write_str("done"),
                Self::Cancelled => f.write_str("cancelled"),
                Self::CouldNotComplete => f.write_str("could_not_complete"),
            }
        }
    }
    impl ::std::str::FromStr for OccurrenceState {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "ready" => Ok(Self::Ready),
                "in_progress" => Ok(Self::InProgress),
                "waiting" => Ok(Self::Waiting),
                "done" => Ok(Self::Done),
                "cancelled" => Ok(Self::Cancelled),
                "could_not_complete" => Ok(Self::CouldNotComplete),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for OccurrenceState {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for OccurrenceState {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for OccurrenceState {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "attempts",
    ///    "blockers",
    ///    "due_at",
    ///    "fields",
    ///    "held",
    ///    "id",
    ///    "kind",
    ///    "prerequisites",
    ///    "revision",
    ///    "state",
    ///    "task_id",
    ///    "team_id",
    ///    "title",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "agent_name": {
    ///      "description": "The last worker on closed work, if any. Open work shows the current worker or assignee.",
    ///      "type": "string"
    ///    },
    ///    "attempts": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "blockers": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Blocker"
    ///      }
    ///    },
    ///    "due_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "fields": {
    ///      "type": "object",
    ///      "additionalProperties": true
    ///    },
    ///    "held": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "type": "string"
    ///    },
    ///    "next_action": {
    ///      "type": "string"
    ///    },
    ///    "outcome_summary": {
    ///      "type": "string"
    ///    },
    ///    "prerequisites": {
    ///      "description": "Why nobody can pick this up right now. Empty when it is claimable.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Prerequisite"
    ///      }
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "schedule_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "seat_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "seat_name": {
    ///      "type": "string"
    ///    },
    ///    "state": {
    ///      "$ref": "#/components/schemas/OccurrenceState"
    ///    },
    ///    "subject": {
    ///      "$ref": "#/components/schemas/Subject"
    ///    },
    ///    "task_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "title": {
    ///      "type": "string"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "verdict": {
    ///      "$ref": "#/components/schemas/VerdictKind"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct OccurrenceSummary {
        ///The last worker on closed work, if any. Open work shows the current worker or assignee.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub agent_name: ::std::option::Option<::std::string::String>,
        pub attempts: i64,
        pub blockers: ::std::vec::Vec<Blocker>,
        pub due_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub fields: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        pub held: bool,
        pub id: ::uuid::Uuid,
        pub kind: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_action: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub outcome_summary: ::std::option::Option<::std::string::String>,
        ///Why nobody can pick this up right now. Empty when it is claimable.
        pub prerequisites: ::std::vec::Vec<Prerequisite>,
        pub revision: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub schedule_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub seat_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub seat_name: ::std::option::Option<::std::string::String>,
        pub state: OccurrenceState,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subject: ::std::option::Option<Subject>,
        pub task_id: ::uuid::Uuid,
        pub team_id: ::uuid::Uuid,
        pub title: ::std::string::String,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub verdict: ::std::option::Option<VerdictKind>,
    }
    impl ::std::convert::From<&OccurrenceSummary> for OccurrenceSummary {
        fn from(value: &OccurrenceSummary) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/OccurrenceSummary"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct OccurrenceSummaryCommitted {
        pub data: OccurrenceSummary,
        pub reference: Reference,
    }
    impl ::std::convert::From<&OccurrenceSummaryCommitted>
    for OccurrenceSummaryCommitted {
        fn from(value: &OccurrenceSummaryCommitted) -> Self {
            value.clone()
        }
    }
    /**One page of an authorized collection. An empty `items` with `complete: true`
is a real empty result. Unavailable data is reported as a problem instead.*/
    ///{
    ///  "description": "One page of an authorized collection. An empty `items` with `complete: true`\nis a real empty result. Unavailable data is reported as a problem instead.",
    ///  "type": "object",
    ///  "required": [
    ///    "complete",
    ///    "items"
    ///  ],
    ///  "properties": {
    ///    "complete": {
    ///      "type": "boolean"
    ///    },
    ///    "items": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/OccurrenceSummary"
    ///      }
    ///    },
    ///    "next_cursor": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct OccurrenceSummaryPage {
        pub complete: bool,
        pub items: ::std::vec::Vec<OccurrenceSummary>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_cursor: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&OccurrenceSummaryPage> for OccurrenceSummaryPage {
        fn from(value: &OccurrenceSummaryPage) -> Self {
            value.clone()
        }
    }
    ///Where a management request came from.
    ///{
    ///  "description": "Where a management request came from.",
    ///  "type": "object",
    ///  "required": [
    ///    "kind",
    ///    "team_id"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "assignment_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "type": "string"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "reference_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Origin {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub agent_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub assignment_id: ::std::option::Option<::uuid::Uuid>,
        pub kind: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub occurrence_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference_id: ::std::option::Option<::uuid::Uuid>,
        pub team_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&Origin> for Origin {
        fn from(value: &Origin) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "summary"
    ///  ],
    ///  "properties": {
    ///    "data": {},
    ///    "known_gaps": {
    ///      "description": "Work not done or not verified. An empty list asserts there is none.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "summary": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Outcome {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub data: ::std::option::Option<::serde_json::Value>,
        ///Work not done or not verified. An empty list asserts there is none.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub known_gaps: ::std::vec::Vec<::std::string::String>,
        pub summary: ::std::string::String,
    }
    impl ::std::convert::From<&Outcome> for Outcome {
        fn from(value: &Outcome) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "status"
    ///  ],
    ///  "properties": {
    ///    "credential": {
    ///      "description": "Node credential. Released exactly once.",
    ///      "type": "string"
    ///    },
    ///    "node_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/PairingStatus"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct PairingOutcome {
        ///Node credential. Released exactly once.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub credential: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub node_id: ::std::option::Option<::uuid::Uuid>,
        pub status: PairingStatus,
    }
    impl ::std::convert::From<&PairingOutcome> for PairingOutcome {
        fn from(value: &PairingOutcome) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "code",
    ///    "expires_at",
    ///    "id",
    ///    "poll_token"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "description": "Shown to the operator, who gives it to the Workspace Admin.",
    ///      "type": "string"
    ///    },
    ///    "expires_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "poll_token": {
    ///      "description": "Lets only this worker collect the credential after confirmation.",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct PairingRequested {
        ///Shown to the operator, who gives it to the Workspace Admin.
        pub code: ::std::string::String,
        pub expires_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub id: ::uuid::Uuid,
        ///Lets only this worker collect the credential after confirmation.
        pub poll_token: ::std::string::String,
    }
    impl ::std::convert::From<&PairingRequested> for PairingRequested {
        fn from(value: &PairingRequested) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "pending",
    ///    "confirmed",
    ///    "redeemed",
    ///    "rejected",
    ///    "expired"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum PairingStatus {
        #[serde(rename = "pending")]
        Pending,
        #[serde(rename = "confirmed")]
        Confirmed,
        #[serde(rename = "redeemed")]
        Redeemed,
        #[serde(rename = "rejected")]
        Rejected,
        #[serde(rename = "expired")]
        Expired,
    }
    impl ::std::convert::From<&Self> for PairingStatus {
        fn from(value: &PairingStatus) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for PairingStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Pending => f.write_str("pending"),
                Self::Confirmed => f.write_str("confirmed"),
                Self::Redeemed => f.write_str("redeemed"),
                Self::Rejected => f.write_str("rejected"),
                Self::Expired => f.write_str("expired"),
            }
        }
    }
    impl ::std::str::FromStr for PairingStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pending" => Ok(Self::Pending),
                "confirmed" => Ok(Self::Confirmed),
                "redeemed" => Ok(Self::Redeemed),
                "rejected" => Ok(Self::Rejected),
                "expired" => Ok(Self::Expired),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for PairingStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for PairingStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for PairingStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Authority an assignment holds over its own team's board.
    ///{
    ///  "description": "Authority an assignment holds over its own team's board.",
    ///  "type": "string",
    ///  "enum": [
    ///    "create_task",
    ///    "handoff",
    ///    "share",
    ///    "review",
    ///    "coach",
    ///    "steward"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum Permission {
        #[serde(rename = "create_task")]
        CreateTask,
        #[serde(rename = "handoff")]
        Handoff,
        #[serde(rename = "share")]
        Share,
        #[serde(rename = "review")]
        Review,
        #[serde(rename = "coach")]
        Coach,
        #[serde(rename = "steward")]
        Steward,
    }
    impl ::std::convert::From<&Self> for Permission {
        fn from(value: &Permission) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for Permission {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::CreateTask => f.write_str("create_task"),
                Self::Handoff => f.write_str("handoff"),
                Self::Share => f.write_str("share"),
                Self::Review => f.write_str("review"),
                Self::Coach => f.write_str("coach"),
                Self::Steward => f.write_str("steward"),
            }
        }
    }
    impl ::std::str::FromStr for Permission {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "create_task" => Ok(Self::CreateTask),
                "handoff" => Ok(Self::Handoff),
                "share" => Ok(Self::Share),
                "review" => Ok(Self::Review),
                "coach" => Ok(Self::Coach),
                "steward" => Ok(Self::Steward),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for Permission {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for Permission {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for Permission {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "adapter",
    ///    "attachments",
    ///    "call_id",
    ///    "destination",
    ///    "material_digest",
    ///    "material_version_id",
    ///    "operation",
    ///    "provider_key"
    ///  ],
    ///  "properties": {
    ///    "adapter": {
    ///      "type": "string"
    ///    },
    ///    "attachments": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "call_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "connection": {
    ///      "type": "string"
    ///    },
    ///    "destination": {
    ///      "type": "string"
    ///    },
    ///    "material_digest": {
    ///      "type": "string"
    ///    },
    ///    "material_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "provider_key": {
    ///      "description": "Stable key for providers that deduplicate.",
    ///      "type": "string"
    ///    },
    ///    "secret_name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Permit {
        pub adapter: ::std::string::String,
        pub attachments: ::std::vec::Vec<::uuid::Uuid>,
        pub call_id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub connection: ::std::option::Option<::std::string::String>,
        pub destination: ::std::string::String,
        pub material_digest: ::std::string::String,
        pub material_version_id: ::uuid::Uuid,
        pub operation: ::std::string::String,
        ///Stable key for providers that deduplicate.
        pub provider_key: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secret_name: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&Permit> for Permit {
        fn from(value: &Permit) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "free",
    ///    "running"
    ///  ],
    ///  "properties": {
    ///    "declined": {
    ///      "description": "Work that this node may not run now, for example because a service in\nfront of Core refused its claim. It stays Ready for other nodes.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "free": {
    ///      "description": "Sessions the node can start now.",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "running": {
    ///      "description": "Sessions still running here. Anything else Core believes is running is recovered.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "wait": {
    ///      "description": "Seconds to wait for work, up to 25.",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct PollNode {
        /**Work that this node may not run now, for example because a service in
front of Core refused its claim. It stays Ready for other nodes.*/
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub declined: ::std::vec::Vec<::uuid::Uuid>,
        ///Sessions the node can start now.
        pub free: i64,
        ///Sessions still running here. Anything else Core believes is running is recovered.
        pub running: ::std::vec::Vec<::uuid::Uuid>,
        ///Seconds to wait for work, up to 25.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub wait: ::std::option::Option<i64>,
    }
    impl ::std::convert::From<&PollNode> for PollNode {
        fn from(value: &PollNode) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "launches",
    ///    "stop"
    ///  ],
    ///  "properties": {
    ///    "launches": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Launch"
    ///      }
    ///    },
    ///    "stop": {
    ///      "description": "Sessions the node must stop because their rights have ended.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct PollResult {
        pub launches: ::std::vec::Vec<Launch>,
        ///Sessions the node must stop because their rights have ended.
        pub stop: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&PollResult> for PollResult {
        fn from(value: &PollResult) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "code",
    ///    "detail",
    ///    "resolver"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "type": "string"
    ///    },
    ///    "detail": {
    ///      "type": "string"
    ///    },
    ///    "resolver": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Prerequisite {
        pub code: ::std::string::String,
        pub detail: ::std::string::String,
        pub resolver: ::std::string::String,
    }
    impl ::std::convert::From<&Prerequisite> for Prerequisite {
        fn from(value: &Prerequisite) -> Self {
            value.clone()
        }
    }
    ///RFC 9457 problem details with more members about the failure.
    ///{
    ///  "description": "RFC 9457 problem details with more members about the failure.",
    ///  "type": "object",
    ///  "required": [
    ///    "detail",
    ///    "reason",
    ///    "retry",
    ///    "status",
    ///    "title",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "current_revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "detail": {
    ///      "type": "string"
    ///    },
    ///    "reason": {
    ///      "$ref": "#/components/schemas/Reason"
    ///    },
    ///    "remedy": {
    ///      "description": "The next safe step, in words an operator can act on.",
    ///      "type": "string"
    ///    },
    ///    "request_id": {
    ///      "type": "string"
    ///    },
    ///    "resolver": {
    ///      "description": "Who can clear the problem, such as `workspace_admin` or `caller`.",
    ///      "type": "string"
    ///    },
    ///    "retry": {
    ///      "$ref": "#/components/schemas/Retry"
    ///    },
    ///    "status": {
    ///      "type": "integer",
    ///      "format": "uint16",
    ///      "maximum": 65535.0,
    ///      "minimum": 0.0
    ///    },
    ///    "target": {
    ///      "description": "The input member or record at fault, when the caller may know about it.",
    ///      "type": "string"
    ///    },
    ///    "title": {
    ///      "type": "string"
    ///    },
    ///    "type": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Problem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub current_revision: ::std::option::Option<i64>,
        pub detail: ::std::string::String,
        pub reason: Reason,
        ///The next safe step, in words an operator can act on.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remedy: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub request_id: ::std::option::Option<::std::string::String>,
        ///Who can clear the problem, such as `workspace_admin` or `caller`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resolver: ::std::option::Option<::std::string::String>,
        pub retry: Retry,
        pub status: u16,
        ///The input member or record at fault, when the caller may know about it.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub target: ::std::option::Option<::std::string::String>,
        pub title: ::std::string::String,
        #[serde(rename = "type")]
        pub type_: ::std::string::String,
    }
    impl ::std::convert::From<&Problem> for Problem {
        fn from(value: &Problem) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "checkpoint_required": {
    ///      "description": "Restarting without a checkpoint would lose something essential.",
    ///      "default": false,
    ///      "type": "boolean"
    ///    },
    ///    "completed_steps": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "next_action": {
    ///      "type": "string"
    ///    },
    ///    "note": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Progress {
        ///Restarting without a checkpoint would lose something essential.
        #[serde(default)]
        pub checkpoint_required: bool,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub completed_steps: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_action: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub note: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&Progress> for Progress {
        fn from(value: &Progress) -> Self {
            value.clone()
        }
    }
    impl ::std::default::Default for Progress {
        fn default() -> Self {
            Self {
                checkpoint_required: Default::default(),
                completed_steps: Default::default(),
                next_action: Default::default(),
                note: Default::default(),
            }
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "digest",
    ///    "media_type",
    ///    "name",
    ///    "purpose"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "digest": {
    ///      "type": "string"
    ///    },
    ///    "media_type": {
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "description": "Adds a version when the artifact already exists on this team.",
    ///      "type": "string"
    ///    },
    ///    "purpose": {
    ///      "type": "string"
    ///    },
    ///    "share_with": {
    ///      "description": "Seats that may open this version. The author can always open it.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "sources": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct PublishArtifact {
        pub claim: Claim,
        pub digest: ::std::string::String,
        pub media_type: ::std::string::String,
        ///Adds a version when the artifact already exists on this team.
        pub name: ::std::string::String,
        pub purpose: ::std::string::String,
        ///Seats that may open this version. The author can always open it.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub share_with: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub sources: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&PublishArtifact> for PublishArtifact {
        fn from(value: &PublishArtifact) -> Self {
            value.clone()
        }
    }
    ///Stable reasons a request can fail. Clients branch on these, never on text.
    ///{
    ///  "description": "Stable reasons a request can fail. Clients branch on these, never on text.",
    ///  "type": "string",
    ///  "enum": [
    ///    "invalid_input",
    ///    "unsupported_interface",
    ///    "unauthenticated",
    ///    "forbidden",
    ///    "not_found",
    ///    "revision_conflict",
    ///    "request_reused",
    ///    "already_exists",
    ///    "already_answered",
    ///    "invalid_transition",
    ///    "claim_lost",
    ///    "claim_race_lost",
    ///    "session_ended",
    ///    "not_eligible",
    ///    "decision_required",
    ///    "prohibited",
    ///    "unresolved_effect",
    ///    "dispatch_blocked",
    ///    "team_not_active",
    ///    "setup_unavailable",
    ///    "expired",
    ///    "rate_limited",
    ///    "too_large",
    ///    "integrity",
    ///    "unavailable",
    ///    "internal"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum Reason {
        #[serde(rename = "invalid_input")]
        InvalidInput,
        #[serde(rename = "unsupported_interface")]
        UnsupportedInterface,
        #[serde(rename = "unauthenticated")]
        Unauthenticated,
        #[serde(rename = "forbidden")]
        Forbidden,
        #[serde(rename = "not_found")]
        NotFound,
        #[serde(rename = "revision_conflict")]
        RevisionConflict,
        #[serde(rename = "request_reused")]
        RequestReused,
        #[serde(rename = "already_exists")]
        AlreadyExists,
        #[serde(rename = "already_answered")]
        AlreadyAnswered,
        #[serde(rename = "invalid_transition")]
        InvalidTransition,
        #[serde(rename = "claim_lost")]
        ClaimLost,
        #[serde(rename = "claim_race_lost")]
        ClaimRaceLost,
        #[serde(rename = "session_ended")]
        SessionEnded,
        #[serde(rename = "not_eligible")]
        NotEligible,
        #[serde(rename = "decision_required")]
        DecisionRequired,
        #[serde(rename = "prohibited")]
        Prohibited,
        #[serde(rename = "unresolved_effect")]
        UnresolvedEffect,
        #[serde(rename = "dispatch_blocked")]
        DispatchBlocked,
        #[serde(rename = "team_not_active")]
        TeamNotActive,
        #[serde(rename = "setup_unavailable")]
        SetupUnavailable,
        #[serde(rename = "expired")]
        Expired,
        #[serde(rename = "rate_limited")]
        RateLimited,
        #[serde(rename = "too_large")]
        TooLarge,
        #[serde(rename = "integrity")]
        Integrity,
        #[serde(rename = "unavailable")]
        Unavailable,
        #[serde(rename = "internal")]
        Internal,
    }
    impl ::std::convert::From<&Self> for Reason {
        fn from(value: &Reason) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for Reason {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::InvalidInput => f.write_str("invalid_input"),
                Self::UnsupportedInterface => f.write_str("unsupported_interface"),
                Self::Unauthenticated => f.write_str("unauthenticated"),
                Self::Forbidden => f.write_str("forbidden"),
                Self::NotFound => f.write_str("not_found"),
                Self::RevisionConflict => f.write_str("revision_conflict"),
                Self::RequestReused => f.write_str("request_reused"),
                Self::AlreadyExists => f.write_str("already_exists"),
                Self::AlreadyAnswered => f.write_str("already_answered"),
                Self::InvalidTransition => f.write_str("invalid_transition"),
                Self::ClaimLost => f.write_str("claim_lost"),
                Self::ClaimRaceLost => f.write_str("claim_race_lost"),
                Self::SessionEnded => f.write_str("session_ended"),
                Self::NotEligible => f.write_str("not_eligible"),
                Self::DecisionRequired => f.write_str("decision_required"),
                Self::Prohibited => f.write_str("prohibited"),
                Self::UnresolvedEffect => f.write_str("unresolved_effect"),
                Self::DispatchBlocked => f.write_str("dispatch_blocked"),
                Self::TeamNotActive => f.write_str("team_not_active"),
                Self::SetupUnavailable => f.write_str("setup_unavailable"),
                Self::Expired => f.write_str("expired"),
                Self::RateLimited => f.write_str("rate_limited"),
                Self::TooLarge => f.write_str("too_large"),
                Self::Integrity => f.write_str("integrity"),
                Self::Unavailable => f.write_str("unavailable"),
                Self::Internal => f.write_str("internal"),
            }
        }
    }
    impl ::std::str::FromStr for Reason {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "invalid_input" => Ok(Self::InvalidInput),
                "unsupported_interface" => Ok(Self::UnsupportedInterface),
                "unauthenticated" => Ok(Self::Unauthenticated),
                "forbidden" => Ok(Self::Forbidden),
                "not_found" => Ok(Self::NotFound),
                "revision_conflict" => Ok(Self::RevisionConflict),
                "request_reused" => Ok(Self::RequestReused),
                "already_exists" => Ok(Self::AlreadyExists),
                "already_answered" => Ok(Self::AlreadyAnswered),
                "invalid_transition" => Ok(Self::InvalidTransition),
                "claim_lost" => Ok(Self::ClaimLost),
                "claim_race_lost" => Ok(Self::ClaimRaceLost),
                "session_ended" => Ok(Self::SessionEnded),
                "not_eligible" => Ok(Self::NotEligible),
                "decision_required" => Ok(Self::DecisionRequired),
                "prohibited" => Ok(Self::Prohibited),
                "unresolved_effect" => Ok(Self::UnresolvedEffect),
                "dispatch_blocked" => Ok(Self::DispatchBlocked),
                "team_not_active" => Ok(Self::TeamNotActive),
                "setup_unavailable" => Ok(Self::SetupUnavailable),
                "expired" => Ok(Self::Expired),
                "rate_limited" => Ok(Self::RateLimited),
                "too_large" => Ok(Self::TooLarge),
                "integrity" => Ok(Self::Integrity),
                "unavailable" => Ok(Self::Unavailable),
                "internal" => Ok(Self::Internal),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for Reason {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for Reason {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for Reason {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "kind",
    ///    "reason",
    ///    "subject"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "evidence": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "guidance": {
    ///      "description": "Guidance report applied, or the rule that conflicted with it.",
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/ChoiceKind"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "subject": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct RecordChoice {
        pub claim: Claim,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        ///Guidance report applied, or the rule that conflicted with it.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub guidance: ::std::option::Option<::std::string::String>,
        pub kind: ChoiceKind,
        pub reason: ::std::string::String,
        pub subject: ::std::string::String,
    }
    impl ::std::convert::From<&RecordChoice> for RecordChoice {
        fn from(value: &RecordChoice) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "action_id",
    ///    "reference",
    ///    "result",
    ///    "source"
    ///  ],
    ///  "properties": {
    ///    "action_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "call_id": {
    ///      "description": "After a retry, conclusive absence must identify the latest call.",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "conclusive": {
    ///      "description": "The source states that no earlier call can still take effect.",
    ///      "default": false,
    ///      "type": "boolean"
    ///    },
    ///    "destination": {
    ///      "description": "Correlation read from the evidence itself.",
    ///      "type": "string"
    ///    },
    ///    "detail": {
    ///      "type": "string"
    ///    },
    ///    "evidence_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "material_digest": {
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "type": "string"
    ///    },
    ///    "result": {
    ///      "$ref": "#/components/schemas/ObservationResult"
    ///    },
    ///    "source": {
    ///      "description": "Independent source, such as an employer record or a receipt.",
    ///      "type": "string"
    ///    },
    ///    "subject": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct RecordObservation {
        pub action_id: ::uuid::Uuid,
        ///After a retry, conclusive absence must identify the latest call.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub call_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub claim: ::std::option::Option<Claim>,
        ///The source states that no earlier call can still take effect.
        #[serde(default)]
        pub conclusive: bool,
        ///Correlation read from the evidence itself.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub destination: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub detail: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub evidence_version_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub material_digest: ::std::option::Option<::std::string::String>,
        pub reference: ::std::string::String,
        pub result: ObservationResult,
        ///Independent source, such as an employer record or a receipt.
        pub source: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subject: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&RecordObservation> for RecordObservation {
        fn from(value: &RecordObservation) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "call_id",
    ///    "kind"
    ///  ],
    ///  "properties": {
    ///    "call_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "detail": {
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/ResponseKind"
    ///    },
    ///    "provider_reference": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct RecordResponse {
        pub call_id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub detail: ::std::option::Option<::std::string::String>,
        pub kind: ResponseKind,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub provider_reference: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&RecordResponse> for RecordResponse {
        fn from(value: &RecordResponse) -> Self {
            value.clone()
        }
    }
    /**A call may have reached the provider even if the sender's attempt
and files are absent from the restored database.*/
    ///{
    ///  "description": "A call may have reached the provider even if the sender's attempt\nand files are absent from the restored database.",
    ///  "type": "object",
    ///  "required": [
    ///    "committed_at",
    ///    "id",
    ///    "material_digest",
    ///    "material_version_id",
    ///    "number",
    ///    "occurrence_id",
    ///    "provider_key"
    ///  ],
    ///  "properties": {
    ///    "agent_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "committed_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "material_digest": {
    ///      "type": "string"
    ///    },
    ///    "material_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "number": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "provider_key": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct RecoveredCall {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub agent_id: ::std::option::Option<::uuid::Uuid>,
        pub committed_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub id: ::uuid::Uuid,
        pub material_digest: ::std::string::String,
        pub material_version_id: ::uuid::Uuid,
        pub number: i64,
        pub occurrence_id: ::uuid::Uuid,
        pub provider_key: ::std::string::String,
    }
    impl ::std::convert::From<&RecoveredCall> for RecoveredCall {
        fn from(value: &RecoveredCall) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "poll_token"
    ///  ],
    ///  "properties": {
    ///    "poll_token": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct RedeemPairing {
        pub poll_token: ::std::string::String,
    }
    impl ::std::convert::From<&RedeemPairing> for RedeemPairing {
        fn from(value: &RedeemPairing) -> Self {
            value.clone()
        }
    }
    ///The durable identity of an accepted write.
    ///{
    ///  "description": "The durable identity of an accepted write.",
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "position",
    ///    "replayed",
    ///    "revision",
    ///    "subject"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "position": {
    ///      "description": "Position of the committed event in the ordered history.",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "replayed": {
    ///      "description": "True when this answer repeats the outcome of an earlier identical request.",
    ///      "type": "boolean"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "subject": {
    ///      "description": "Record type, such as `team` or `occurrence`.",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Reference {
        pub id: ::uuid::Uuid,
        ///Position of the committed event in the ordered history.
        pub position: i64,
        ///True when this answer repeats the outcome of an earlier identical request.
        pub replayed: bool,
        pub revision: i64,
        ///Record type, such as `team` or `occurrence`.
        pub subject: ::std::string::String,
    }
    impl ::std::convert::From<&Reference> for Reference {
        fn from(value: &Reference) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct RenewLease {
        pub claim: Claim,
    }
    impl ::std::convert::From<&RenewLease> for RenewLease {
        fn from(value: &RenewLease) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "consequences",
    ///    "question"
    ///  ],
    ///  "properties": {
    ///    "approval": {
    ///      "$ref": "#/components/schemas/ApprovalSubject"
    ///    },
    ///    "blocks": {
    ///      "description": "End the attempt and wait for the answer. Defaults to true.",
    ///      "type": "boolean"
    ///    },
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "consequences": {
    ///      "type": "string"
    ///    },
    ///    "context": {
    ///      "type": "string"
    ///    },
    ///    "evidence": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "operation": {
    ///      "description": "Reserved judgment or approval this question concerns.",
    ///      "type": "string"
    ///    },
    ///    "options": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/DecisionOption"
    ///      }
    ///    },
    ///    "progress": {
    ///      "$ref": "#/components/schemas/Progress"
    ///    },
    ///    "question": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct RequestDecision {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub approval: ::std::option::Option<ApprovalSubject>,
        ///End the attempt and wait for the answer. Defaults to true.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub blocks: ::std::option::Option<bool>,
        pub claim: Claim,
        pub consequences: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub context: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        ///Reserved judgment or approval this question concerns.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub operation: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub options: ::std::vec::Vec<DecisionOption>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub progress: ::std::option::Option<Progress>,
        pub question: ::std::string::String,
    }
    impl ::std::convert::From<&RequestDecision> for RequestDecision {
        fn from(value: &RequestDecision) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "question",
    ///    "approval",
    ///    "review"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum RequestKind {
        #[serde(rename = "question")]
        Question,
        #[serde(rename = "approval")]
        Approval,
        #[serde(rename = "review")]
        Review,
    }
    impl ::std::convert::From<&Self> for RequestKind {
        fn from(value: &RequestKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for RequestKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Question => f.write_str("question"),
                Self::Approval => f.write_str("approval"),
                Self::Review => f.write_str("review"),
            }
        }
    }
    impl ::std::str::FromStr for RequestKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "question" => Ok(Self::Question),
                "approval" => Ok(Self::Approval),
                "review" => Ok(Self::Review),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for RequestKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for RequestKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for RequestKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Sent by an unregistered worker. Grants nothing until an admin confirms it.
    ///{
    ///  "description": "Sent by an unregistered worker. Grants nothing until an admin confirms it.",
    ///  "type": "object",
    ///  "required": [
    ///    "machine",
    ///    "node_name",
    ///    "platform",
    ///    "workspace_id"
    ///  ],
    ///  "properties": {
    ///    "machine": {
    ///      "description": "Stable identity the operator can read on the machine itself.",
    ///      "type": "string"
    ///    },
    ///    "node_name": {
    ///      "type": "string"
    ///    },
    ///    "platform": {
    ///      "type": "string"
    ///    },
    ///    "workspace_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct RequestPairing {
        ///Stable identity the operator can read on the machine itself.
        pub machine: ::std::string::String,
        pub node_name: ::std::string::String,
        pub platform: ::std::string::String,
        pub workspace_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&RequestPairing> for RequestPairing {
        fn from(value: &RequestPairing) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "open",
    ///    "deferred",
    ///    "answered",
    ///    "withdrawn",
    ///    "superseded"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum RequestStatus {
        #[serde(rename = "open")]
        Open,
        #[serde(rename = "deferred")]
        Deferred,
        #[serde(rename = "answered")]
        Answered,
        #[serde(rename = "withdrawn")]
        Withdrawn,
        #[serde(rename = "superseded")]
        Superseded,
    }
    impl ::std::convert::From<&Self> for RequestStatus {
        fn from(value: &RequestStatus) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for RequestStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Open => f.write_str("open"),
                Self::Deferred => f.write_str("deferred"),
                Self::Answered => f.write_str("answered"),
                Self::Withdrawn => f.write_str("withdrawn"),
                Self::Superseded => f.write_str("superseded"),
            }
        }
    }
    impl ::std::str::FromStr for RequestStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "open" => Ok(Self::Open),
                "deferred" => Ok(Self::Deferred),
                "answered" => Ok(Self::Answered),
                "withdrawn" => Ok(Self::Withdrawn),
                "superseded" => Ok(Self::Superseded),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for RequestStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for RequestStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for RequestStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "accessible",
    ///    "name",
    ///    "version_id"
    ///  ],
    ///  "properties": {
    ///    "accessible": {
    ///      "description": "False when this caller may know of the reference but not open it.",
    ///      "type": "boolean"
    ///    },
    ///    "artifact_name": {
    ///      "type": "string"
    ///    },
    ///    "digest": {
    ///      "type": "string"
    ///    },
    ///    "media_type": {
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "version": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ResolvedInput {
        ///False when this caller may know of the reference but not open it.
        pub accessible: bool,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub artifact_name: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub digest: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub media_type: ::std::option::Option<::std::string::String>,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub version: ::std::option::Option<i64>,
        pub version_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&ResolvedInput> for ResolvedInput {
        fn from(value: &ResolvedInput) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "acknowledged",
    ///    "refused",
    ///    "not_sent",
    ///    "unknown"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum ResponseKind {
        #[serde(rename = "acknowledged")]
        Acknowledged,
        #[serde(rename = "refused")]
        Refused,
        #[serde(rename = "not_sent")]
        NotSent,
        #[serde(rename = "unknown")]
        Unknown,
    }
    impl ::std::convert::From<&Self> for ResponseKind {
        fn from(value: &ResponseKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for ResponseKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Acknowledged => f.write_str("acknowledged"),
                Self::Refused => f.write_str("refused"),
                Self::NotSent => f.write_str("not_sent"),
                Self::Unknown => f.write_str("unknown"),
            }
        }
    }
    impl ::std::str::FromStr for ResponseKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "acknowledged" => Ok(Self::Acknowledged),
                "refused" => Ok(Self::Refused),
                "not_sent" => Ok(Self::NotSent),
                "unknown" => Ok(Self::Unknown),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for ResponseKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for ResponseKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for ResponseKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///The saved progress plus what changed after it was saved.
    ///{
    ///  "description": "The saved progress plus what changed after it was saved.",
    ///  "type": "object",
    ///  "required": [
    ///    "newer_actions",
    ///    "newer_decisions"
    ///  ],
    ///  "properties": {
    ///    "checkpoint": {
    ///      "$ref": "#/components/schemas/Checkpoint"
    ///    },
    ///    "gap": {
    ///      "description": "Present when the task history shows progress that no checkpoint covers.",
    ///      "type": "string"
    ///    },
    ///    "newer_actions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "newer_decisions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Restore {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub checkpoint: ::std::option::Option<Checkpoint>,
        ///Present when the task history shows progress that no checkpoint covers.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub gap: ::std::option::Option<::std::string::String>,
        pub newer_actions: ::std::vec::Vec<::uuid::Uuid>,
        pub newer_decisions: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&Restore> for Restore {
        fn from(value: &Restore) -> Self {
            value.clone()
        }
    }
    ///What a caller may safely do with the same intent.
    ///{
    ///  "description": "What a caller may safely do with the same intent.",
    ///  "type": "string",
    ///  "enum": [
    ///    "same_request",
    ///    "after_fresh_read",
    ///    "after_correction",
    ///    "never"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum Retry {
        #[serde(rename = "same_request")]
        SameRequest,
        #[serde(rename = "after_fresh_read")]
        AfterFreshRead,
        #[serde(rename = "after_correction")]
        AfterCorrection,
        #[serde(rename = "never")]
        Never,
    }
    impl ::std::convert::From<&Self> for Retry {
        fn from(value: &Retry) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for Retry {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::SameRequest => f.write_str("same_request"),
                Self::AfterFreshRead => f.write_str("after_fresh_read"),
                Self::AfterCorrection => f.write_str("after_correction"),
                Self::Never => f.write_str("never"),
            }
        }
    }
    impl ::std::str::FromStr for Retry {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "same_request" => Ok(Self::SameRequest),
                "after_fresh_read" => Ok(Self::AfterFreshRead),
                "after_correction" => Ok(Self::AfterCorrection),
                "never" => Ok(Self::Never),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for Retry {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for Retry {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for Retry {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "kind",
    ///    "name",
    ///    "reason",
    ///    "since"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/RouteKind"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "occurrence_id": {
    ///      "description": "Board item a manager seat claims in order to answer.",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "since": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Route {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub id: ::std::option::Option<::uuid::Uuid>,
        pub kind: RouteKind,
        pub name: ::std::string::String,
        ///Board item a manager seat claims in order to answer.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub occurrence_id: ::std::option::Option<::uuid::Uuid>,
        pub reason: ::std::string::String,
        pub since: ::chrono::DateTime<::chrono::offset::Utc>,
    }
    impl ::std::convert::From<&Route> for Route {
        fn from(value: &Route) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "user",
    ///    "seat",
    ///    "nobody"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum RouteKind {
        #[serde(rename = "user")]
        User,
        #[serde(rename = "seat")]
        Seat,
        #[serde(rename = "nobody")]
        Nobody,
    }
    impl ::std::convert::From<&Self> for RouteKind {
        fn from(value: &RouteKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for RouteKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::User => f.write_str("user"),
                Self::Seat => f.write_str("seat"),
                Self::Nobody => f.write_str("nobody"),
            }
        }
    }
    impl ::std::str::FromStr for RouteKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "user" => Ok(Self::User),
                "seat" => Ok(Self::Seat),
                "nobody" => Ok(Self::Nobody),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for RouteKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for RouteKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for RouteKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    /**One rule with a stable key. `operation` ties it to something Core can enforce,
for example `submit_application`, `choice.exclude` or `handoff`.*/
    ///{
    ///  "description": "One rule with a stable key. `operation` ties it to something Core can enforce,\nfor example `submit_application`, `choice.exclude` or `handoff`.",
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "text"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "text": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Rule {
        pub key: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub operation: ::std::option::Option<::std::string::String>,
        pub text: ::std::string::String,
    }
    impl ::std::convert::From<&Rule> for Rule {
        fn from(value: &Rule) -> Self {
            value.clone()
        }
    }
    ///Preferences, prohibitions and reserved judgments stay distinguishable.
    ///{
    ///  "description": "Preferences, prohibitions and reserved judgments stay distinguishable.",
    ///  "type": "object",
    ///  "properties": {
    ///    "evidence": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Rule"
    ///      }
    ///    },
    ///    "preferences": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Rule"
    ///      }
    ///    },
    ///    "prohibitions": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Rule"
    ///      }
    ///    },
    ///    "reserved": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Rule"
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct Rules {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub evidence: ::std::vec::Vec<Rule>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub preferences: ::std::vec::Vec<Rule>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub prohibitions: ::std::vec::Vec<Rule>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub reserved: ::std::vec::Vec<Rule>,
    }
    impl ::std::convert::From<&Rules> for Rules {
        fn from(value: &Rules) -> Self {
            value.clone()
        }
    }
    impl ::std::default::Default for Rules {
        fn default() -> Self {
            Self {
                evidence: Default::default(),
                preferences: Default::default(),
                prohibitions: Default::default(),
                reserved: Default::default(),
            }
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "completed_steps",
    ///    "next_action"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "completed_steps": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "evidence": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "files": {
    ///      "description": "Files already uploaded as blobs. Core verifies each before promotion.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/CheckpointFile"
    ///      }
    ///    },
    ///    "next_action": {
    ///      "type": "string"
    ///    },
    ///    "notes": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SaveCheckpoint {
        pub claim: Claim,
        pub completed_steps: ::std::vec::Vec<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        ///Files already uploaded as blobs. Core verifies each before promotion.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub files: ::std::vec::Vec<CheckpointFile>,
        pub next_action: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub notes: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&SaveCheckpoint> for SaveCheckpoint {
        fn from(value: &SaveCheckpoint) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "content",
    ///    "kind"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "content": {
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/MemoryKind"
    ///    },
    ///    "sources": {
    ///      "description": "Sources whose current access decides whether this memory is usable.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SaveMemory {
        pub claim: Claim,
        pub content: ::std::string::String,
        pub kind: MemoryKind,
        ///Sources whose current access decides whether this memory is usable.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub sources: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&SaveMemory> for SaveMemory {
        fn from(value: &SaveMemory) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "name",
    ///    "skill"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "skill": {
    ///      "$ref": "#/components/schemas/SkillBody"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SavePrivateSkill {
        pub claim: Claim,
        pub name: ::std::string::String,
        pub skill: SkillBody,
    }
    impl ::std::convert::From<&SavePrivateSkill> for SavePrivateSkill {
        fn from(value: &SavePrivateSkill) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "instructions",
    ///    "max_parallel",
    ///    "name",
    ///    "responsibility",
    ///    "revision",
    ///    "role",
    ///    "team_id",
    ///    "wake"
    ///  ],
    ///  "properties": {
    ///    "assignment": {
    ///      "$ref": "#/components/schemas/Assignment"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "instructions": {
    ///      "type": "string"
    ///    },
    ///    "max_parallel": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "next_check_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "responsibility": {
    ///      "type": "string"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "role": {
    ///      "$ref": "#/components/schemas/SeatRole"
    ///    },
    ///    "supervisor_seat_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "wake": {
    ///      "$ref": "#/components/schemas/WakeRule"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Seat {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub assignment: ::std::option::Option<Assignment>,
        pub id: ::uuid::Uuid,
        pub instructions: ::std::string::String,
        pub max_parallel: i64,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_check_at: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        pub responsibility: ::std::string::String,
        pub revision: i64,
        pub role: SeatRole,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub supervisor_seat_id: ::std::option::Option<::uuid::Uuid>,
        pub team_id: ::uuid::Uuid,
        pub wake: WakeRule,
    }
    impl ::std::convert::From<&Seat> for Seat {
        fn from(value: &Seat) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "worker",
    ///    "manager",
    ///    "reviewer",
    ///    "observer"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum SeatRole {
        #[serde(rename = "worker")]
        Worker,
        #[serde(rename = "manager")]
        Manager,
        #[serde(rename = "reviewer")]
        Reviewer,
        #[serde(rename = "observer")]
        Observer,
    }
    impl ::std::convert::From<&Self> for SeatRole {
        fn from(value: &SeatRole) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for SeatRole {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Worker => f.write_str("worker"),
                Self::Manager => f.write_str("manager"),
                Self::Reviewer => f.write_str("reviewer"),
                Self::Observer => f.write_str("observer"),
            }
        }
    }
    impl ::std::str::FromStr for SeatRole {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "worker" => Ok(Self::Worker),
                "manager" => Ok(Self::Manager),
                "reviewer" => Ok(Self::Reviewer),
                "observer" => Ok(Self::Observer),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for SeatRole {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for SeatRole {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for SeatRole {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///Authorized context for one attempt.
    ///{
    ///  "description": "Authorized context for one attempt.",
    ///  "type": "object",
    ///  "required": [
    ///    "agent",
    ///    "authority",
    ///    "guidance",
    ///    "memories",
    ///    "seat",
    ///    "seats",
    ///    "session_id",
    ///    "skills",
    ///    "team",
    ///    "workspace_id"
    ///  ],
    ///  "properties": {
    ///    "agent": {
    ///      "$ref": "#/components/schemas/Agent"
    ///    },
    ///    "authority": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Authority"
    ///      }
    ///    },
    ///    "guidance": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/LearningReport"
    ///      }
    ///    },
    ///    "memories": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Memory"
    ///      }
    ///    },
    ///    "seat": {
    ///      "$ref": "#/components/schemas/Seat"
    ///    },
    ///    "seats": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Seat"
    ///      }
    ///    },
    ///    "session_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "skills": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/SkillVersion"
    ///      }
    ///    },
    ///    "team": {
    ///      "$ref": "#/components/schemas/Team"
    ///    },
    ///    "workspace_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct SessionContext {
        pub agent: Agent,
        pub authority: ::std::vec::Vec<Authority>,
        pub guidance: ::std::vec::Vec<LearningReport>,
        pub memories: ::std::vec::Vec<Memory>,
        pub seat: Seat,
        pub seats: ::std::vec::Vec<Seat>,
        pub session_id: ::uuid::Uuid,
        pub skills: ::std::vec::Vec<SkillVersion>,
        pub team: Team,
        pub workspace_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&SessionContext> for SessionContext {
        fn from(value: &SessionContext) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "audience",
    ///    "id",
    ///    "purpose",
    ///    "since"
    ///  ],
    ///  "properties": {
    ///    "audience": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "purpose": {
    ///      "type": "string"
    ///    },
    ///    "revoked_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "seat_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "since": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Share {
        pub audience: ::std::string::String,
        pub id: ::uuid::Uuid,
        pub purpose: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub revoked_at: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub seat_id: ::std::option::Option<::uuid::Uuid>,
        pub since: ::chrono::DateTime<::chrono::offset::Utc>,
    }
    impl ::std::convert::From<&Share> for Share {
        fn from(value: &Share) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "output",
    ///    "procedure",
    ///    "purpose",
    ///    "stop_conditions"
    ///  ],
    ///  "properties": {
    ///    "inputs": {
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "output": {
    ///      "type": "string"
    ///    },
    ///    "procedure": {
    ///      "type": "string"
    ///    },
    ///    "purpose": {
    ///      "type": "string"
    ///    },
    ///    "stop_conditions": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "tools": {
    ///      "description": "Operations the procedure needs. A missing one blocks its use.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SkillBody {
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub inputs: ::std::vec::Vec<::std::string::String>,
        pub output: ::std::string::String,
        pub procedure: ::std::string::String,
        pub purpose: ::std::string::String,
        pub stop_conditions: ::std::vec::Vec<::std::string::String>,
        ///Operations the procedure needs. A missing one blocks its use.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub tools: ::std::vec::Vec<::std::string::String>,
    }
    impl ::std::convert::From<&SkillBody> for SkillBody {
        fn from(value: &SkillBody) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "audience",
    ///    "purpose",
    ///    "skill_version_id"
    ///  ],
    ///  "properties": {
    ///    "audience": {
    ///      "type": "string"
    ///    },
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "purpose": {
    ///      "type": "string"
    ///    },
    ///    "skill_version_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SkillPublishRequest {
        pub audience: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub claim: ::std::option::Option<Claim>,
        pub purpose: ::std::string::String,
        pub skill_version_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&SkillPublishRequest> for SkillPublishRequest {
        fn from(value: &SkillPublishRequest) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "private",
    ///    "proposed",
    ///    "published",
    ///    "withdrawn"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum SkillStatus {
        #[serde(rename = "private")]
        Private,
        #[serde(rename = "proposed")]
        Proposed,
        #[serde(rename = "published")]
        Published,
        #[serde(rename = "withdrawn")]
        Withdrawn,
    }
    impl ::std::convert::From<&Self> for SkillStatus {
        fn from(value: &SkillStatus) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for SkillStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Private => f.write_str("private"),
                Self::Proposed => f.write_str("proposed"),
                Self::Published => f.write_str("published"),
                Self::Withdrawn => f.write_str("withdrawn"),
            }
        }
    }
    impl ::std::str::FromStr for SkillStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "private" => Ok(Self::Private),
                "proposed" => Ok(Self::Proposed),
                "published" => Ok(Self::Published),
                "withdrawn" => Ok(Self::Withdrawn),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for SkillStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for SkillStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for SkillStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "author",
    ///    "created_at",
    ///    "id",
    ///    "missing_tools",
    ///    "name",
    ///    "revision",
    ///    "seat_ids",
    ///    "skill",
    ///    "skill_id",
    ///    "status",
    ///    "version"
    ///  ],
    ///  "properties": {
    ///    "author": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "missing_tools": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "seat_ids": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "skill": {
    ///      "$ref": "#/components/schemas/SkillBody"
    ///    },
    ///    "skill_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/SkillStatus"
    ///    },
    ///    "version": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct SkillVersion {
        pub author: Actor,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub id: ::uuid::Uuid,
        pub missing_tools: ::std::vec::Vec<::std::string::String>,
        pub name: ::std::string::String,
        pub revision: i64,
        pub seat_ids: ::std::vec::Vec<::uuid::Uuid>,
        pub skill: SkillBody,
        pub skill_id: ::uuid::Uuid,
        pub status: SkillStatus,
        pub version: i64,
    }
    impl ::std::convert::From<&SkillVersion> for SkillVersion {
        fn from(value: &SkillVersion) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/SkillVersion"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct SkillVersionCommitted {
        pub data: SkillVersion,
        pub reference: Reference,
    }
    impl ::std::convert::From<&SkillVersionCommitted> for SkillVersionCommitted {
        fn from(value: &SkillVersionCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "ambiguous",
    ///    "id",
    ///    "key",
    ///    "kind",
    ///    "label",
    ///    "observations"
    ///  ],
    ///  "properties": {
    ///    "ambiguous": {
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "type": "string"
    ///    },
    ///    "label": {
    ///      "type": "string"
    ///    },
    ///    "observations": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Subject {
        pub ambiguous: bool,
        pub id: ::uuid::Uuid,
        pub key: ::std::string::String,
        pub kind: ::std::string::String,
        pub label: ::std::string::String,
        pub observations: i64,
    }
    impl ::std::convert::From<&Subject> for Subject {
        fn from(value: &Subject) -> Self {
            value.clone()
        }
    }
    ///What the work concerns, such as one job opening.
    ///{
    ///  "description": "What the work concerns, such as one job opening.",
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "kind"
    ///  ],
    ///  "properties": {
    ///    "ambiguous": {
    ///      "default": false,
    ///      "type": "boolean"
    ///    },
    ///    "exclusive": {
    ///      "description": "At most one task of this kind may exist for the subject on this team.",
    ///      "default": false,
    ///      "type": "boolean"
    ///    },
    ///    "key": {
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "type": "string"
    ///    },
    ///    "label": {
    ///      "type": "string"
    ///    },
    ///    "observed": {}
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct SubjectRef {
        #[serde(default)]
        pub ambiguous: bool,
        ///At most one task of this kind may exist for the subject on this team.
        #[serde(default)]
        pub exclusive: bool,
        pub key: ::std::string::String,
        pub kind: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub label: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub observed: ::std::option::Option<::serde_json::Value>,
    }
    impl ::std::convert::From<&SubjectRef> for SubjectRef {
        fn from(value: &SubjectRef) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "constraints",
    ///    "created_at",
    ///    "created_by",
    ///    "criteria",
    ///    "evidence",
    ///    "fields",
    ///    "id",
    ///    "inputs",
    ///    "instructions",
    ///    "kind",
    ///    "revision",
    ///    "team_id",
    ///    "title",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "constraints": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "created_by": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "criteria": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Criterion"
    ///      }
    ///    },
    ///    "evidence": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "fields": {
    ///      "type": "object",
    ///      "additionalProperties": true
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "inputs": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/ResolvedInput"
    ///      }
    ///    },
    ///    "instructions": {
    ///      "type": "string"
    ///    },
    ///    "kind": {
    ///      "type": "string"
    ///    },
    ///    "origin": {
    ///      "$ref": "#/components/schemas/Origin"
    ///    },
    ///    "pickup_within_seconds": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "schedule_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "subject": {
    ///      "$ref": "#/components/schemas/Subject"
    ///    },
    ///    "team_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "title": {
    ///      "type": "string"
    ///    },
    ///    "updated_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Task {
        pub constraints: ::std::vec::Vec<::std::string::String>,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub created_by: Actor,
        pub criteria: ::std::vec::Vec<Criterion>,
        pub evidence: ::std::vec::Vec<::std::string::String>,
        pub fields: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        pub id: ::uuid::Uuid,
        pub inputs: ::std::vec::Vec<ResolvedInput>,
        pub instructions: ::std::string::String,
        pub kind: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub origin: ::std::option::Option<Origin>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub pickup_within_seconds: ::std::option::Option<i64>,
        pub revision: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub schedule_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub subject: ::std::option::Option<Subject>,
        pub team_id: ::uuid::Uuid,
        pub title: ::std::string::String,
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }
    impl ::std::convert::From<&Task> for Task {
        fn from(value: &Task) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "occurrence_id",
    ///    "revision",
    ///    "state"
    ///  ],
    ///  "properties": {
    ///    "evidence_recorded": {
    ///      "description": "Whether this change recorded evidence. Absent on older replies.",
    ///      "type": "boolean"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "state": {
    ///      "$ref": "#/components/schemas/OccurrenceState"
    ///    },
    ///    "used_skill_version_ids": {
    ///      "description": "Worker-reported, session-visible versions. Omitted without a report.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "verdict": {
    ///      "$ref": "#/components/schemas/VerdictKind"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct TaskUpdated {
        ///Whether this change recorded evidence. Absent on older replies.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub evidence_recorded: ::std::option::Option<bool>,
        pub occurrence_id: ::uuid::Uuid,
        pub revision: i64,
        pub state: OccurrenceState,
        ///Worker-reported, session-visible versions. Omitted without a report.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub used_skill_version_ids: ::std::vec::Vec<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub verdict: ::std::option::Option<VerdictKind>,
    }
    impl ::std::convert::From<&TaskUpdated> for TaskUpdated {
        fn from(value: &TaskUpdated) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/TaskUpdated"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct TaskUpdatedCommitted {
        pub data: TaskUpdated,
        pub reference: Reference,
    }
    impl ::std::convert::From<&TaskUpdatedCommitted> for TaskUpdatedCommitted {
        fn from(value: &TaskUpdatedCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "definition_revision",
    ///    "fields",
    ///    "goal",
    ///    "id",
    ///    "kind",
    ///    "name",
    ///    "revision",
    ///    "rules",
    ///    "seats",
    ///    "status",
    ///    "workspace_id"
    ///  ],
    ///  "properties": {
    ///    "archived_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "created_at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "definition_revision": {
    ///      "description": "Changes only when goal, rules or fields change. Approvals bind to it.",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "fields": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Field"
    ///      }
    ///    },
    ///    "goal": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "kind": {
    ///      "$ref": "#/components/schemas/TeamKind"
    ///    },
    ///    "name": {
    ///      "type": "string"
    ///    },
    ///    "resolver_user_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "rules": {
    ///      "$ref": "#/components/schemas/Rules"
    ///    },
    ///    "seats": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Seat"
    ///      }
    ///    },
    ///    "setup_id": {
    ///      "description": "Returned to workspace admins by get_team so they can reopen the original setup.",
    ///      "type": "string"
    ///    },
    ///    "status": {
    ///      "$ref": "#/components/schemas/TeamStatus"
    ///    },
    ///    "supervisor_user_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "template_version": {
    ///      "type": "string"
    ///    },
    ///    "workspace_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Team {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub archived_at: ::std::option::Option<
            ::chrono::DateTime<::chrono::offset::Utc>,
        >,
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///Changes only when goal, rules or fields change. Approvals bind to it.
        pub definition_revision: i64,
        pub fields: ::std::vec::Vec<Field>,
        pub goal: ::std::string::String,
        pub id: ::uuid::Uuid,
        pub kind: TeamKind,
        pub name: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub resolver_user_id: ::std::option::Option<::uuid::Uuid>,
        pub revision: i64,
        pub rules: Rules,
        pub seats: ::std::vec::Vec<Seat>,
        ///Returned to workspace admins by get_team so they can reopen the original setup.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub setup_id: ::std::option::Option<::std::string::String>,
        pub status: TeamStatus,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub supervisor_user_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub template_version: ::std::option::Option<::std::string::String>,
        pub workspace_id: ::uuid::Uuid,
    }
    impl ::std::convert::From<&Team> for Team {
        fn from(value: &Team) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "blank",
    ///    "job-search",
    ///    "engineering",
    ///    "workforce-management"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum TeamKind {
        #[serde(rename = "blank")]
        Blank,
        #[serde(rename = "job-search")]
        JobSearch,
        #[serde(rename = "engineering")]
        Engineering,
        #[serde(rename = "workforce-management")]
        WorkforceManagement,
    }
    impl ::std::convert::From<&Self> for TeamKind {
        fn from(value: &TeamKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for TeamKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Blank => f.write_str("blank"),
                Self::JobSearch => f.write_str("job-search"),
                Self::Engineering => f.write_str("engineering"),
                Self::WorkforceManagement => f.write_str("workforce-management"),
            }
        }
    }
    impl ::std::str::FromStr for TeamKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "blank" => Ok(Self::Blank),
                "job-search" => Ok(Self::JobSearch),
                "engineering" => Ok(Self::Engineering),
                "workforce-management" => Ok(Self::WorkforceManagement),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for TeamKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for TeamKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for TeamKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "active",
    ///    "paused",
    ///    "archived"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum TeamStatus {
        #[serde(rename = "active")]
        Active,
        #[serde(rename = "paused")]
        Paused,
        #[serde(rename = "archived")]
        Archived,
    }
    impl ::std::convert::From<&Self> for TeamStatus {
        fn from(value: &TeamStatus) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for TeamStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Active => f.write_str("active"),
                Self::Paused => f.write_str("paused"),
                Self::Archived => f.write_str("archived"),
            }
        }
    }
    impl ::std::str::FromStr for TeamStatus {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "active" => Ok(Self::Active),
                "paused" => Ok(Self::Paused),
                "archived" => Ok(Self::Archived),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for TeamStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for TeamStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for TeamStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "need",
    ///    "operation",
    ///    "scope"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "need": {
    ///      "type": "string"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "scope": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct ToolRequest {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub claim: ::std::option::Option<Claim>,
        pub need: ::std::string::String,
        pub operation: ::std::string::String,
        pub scope: ::std::string::String,
    }
    impl ::std::convert::From<&ToolRequest> for ToolRequest {
        fn from(value: &ToolRequest) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "account",
    ///    "adapter",
    ///    "connection",
    ///    "id",
    ///    "resource"
    ///  ],
    ///  "properties": {
    ///    "account": {
    ///      "type": "string"
    ///    },
    ///    "adapter": {
    ///      "type": "string"
    ///    },
    ///    "connection": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "remaining_uses": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "resource": {
    ///      "type": "string"
    ///    },
    ///    "secret_name": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ToolUse {
        pub account: ::std::string::String,
        pub adapter: ::std::string::String,
        pub connection: ::std::string::String,
        pub id: ::uuid::Uuid,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remaining_uses: ::std::option::Option<i64>,
        pub resource: ::std::string::String,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub secret_name: ::std::option::Option<::std::string::String>,
    }
    impl ::std::convert::From<&ToolUse> for ToolUse {
        fn from(value: &ToolUse) -> Self {
            value.clone()
        }
    }
    ///An accepted write and the state it committed.
    ///{
    ///  "description": "An accepted write and the state it committed.",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "reference"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/ToolUse"
    ///    },
    ///    "reference": {
    ///      "$ref": "#/components/schemas/Reference"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct ToolUseCommitted {
        pub data: ToolUse,
        pub reference: Reference,
    }
    impl ::std::convert::From<&ToolUseCommitted> for ToolUseCommitted {
        fn from(value: &ToolUseCommitted) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "actor",
    ///    "at",
    ///    "evidence",
    ///    "from",
    ///    "position",
    ///    "reason",
    ///    "to"
    ///  ],
    ///  "properties": {
    ///    "actor": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "attempt_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "decision_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "evidence": {
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "from": {
    ///      "$ref": "#/components/schemas/OccurrenceState"
    ///    },
    ///    "position": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "to": {
    ///      "$ref": "#/components/schemas/OccurrenceState"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Transition {
        pub actor: Actor,
        pub at: ::chrono::DateTime<::chrono::offset::Utc>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attempt_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub decision_id: ::std::option::Option<::uuid::Uuid>,
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        pub from: OccurrenceState,
        pub position: i64,
        pub reason: ::std::string::String,
        pub to: OccurrenceState,
    }
    impl ::std::convert::From<&Transition> for Transition {
        fn from(value: &Transition) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "change",
    ///    "claim",
    ///    "expected_revision"
    ///  ],
    ///  "properties": {
    ///    "answer": {
    ///      "$ref": "#/components/schemas/AnswerInput"
    ///    },
    ///    "blocker": {
    ///      "$ref": "#/components/schemas/BlockerInput"
    ///    },
    ///    "change": {
    ///      "$ref": "#/components/schemas/Change"
    ///    },
    ///    "checks": {
    ///      "description": "Results of the checks named in the criteria.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/CriterionResult"
    ///      }
    ///    },
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "evidence": {
    ///      "description": "Exact artifact versions that support this change.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    },
    ///    "expected_revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "failure": {
    ///      "$ref": "#/components/schemas/FailureInput"
    ///    },
    ///    "fields": {
    ///      "type": "object",
    ///      "additionalProperties": true
    ///    },
    ///    "model": {
    ///      "type": "string"
    ///    },
    ///    "next_action": {
    ///      "type": "string"
    ///    },
    ///    "next_seat": {
    ///      "description": "Required for `handoff`. Name of a seat on the same team.",
    ///      "type": "string"
    ///    },
    ///    "outcome": {
    ///      "$ref": "#/components/schemas/Outcome"
    ///    },
    ///    "progress": {
    ///      "$ref": "#/components/schemas/Progress"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "usage": {},
    ///    "used_skill_version_ids": {
    ///      "description": "Optional version IDs of procedures you actually followed on this attempt.\nOmit skills that were merely available in the session context.",
    ///      "default": [],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "uuid"
    ///      }
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct UpdateTask {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub answer: ::std::option::Option<AnswerInput>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub blocker: ::std::option::Option<BlockerInput>,
        pub change: Change,
        ///Results of the checks named in the criteria.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub checks: ::std::vec::Vec<CriterionResult>,
        pub claim: Claim,
        ///Exact artifact versions that support this change.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub evidence: ::std::vec::Vec<::uuid::Uuid>,
        pub expected_revision: i64,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub failure: ::std::option::Option<FailureInput>,
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub fields: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub model: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_action: ::std::option::Option<::std::string::String>,
        ///Required for `handoff`. Name of a seat on the same team.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub next_seat: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub outcome: ::std::option::Option<Outcome>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub progress: ::std::option::Option<Progress>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reason: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub usage: ::std::option::Option<::serde_json::Value>,
        /**Optional version IDs of procedures you actually followed on this attempt.
Omit skills that were merely available in the session context.*/
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub used_skill_version_ids: ::std::vec::Vec<::uuid::Uuid>,
    }
    impl ::std::convert::From<&UpdateTask> for UpdateTask {
        fn from(value: &UpdateTask) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "claim",
    ///    "operation",
    ///    "resource"
    ///  ],
    ///  "properties": {
    ///    "claim": {
    ///      "$ref": "#/components/schemas/Claim"
    ///    },
    ///    "operation": {
    ///      "type": "string"
    ///    },
    ///    "resource": {
    ///      "type": "string"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct UseTool {
        pub claim: Claim,
        pub operation: ::std::string::String,
        pub resource: ::std::string::String,
    }
    impl ::std::convert::From<&UseTool> for UseTool {
        fn from(value: &UseTool) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "at",
    ///    "effective",
    ///    "evaluator",
    ///    "id",
    ///    "independent",
    ///    "occurrence_id",
    ///    "reason",
    ///    "results",
    ///    "task_revision",
    ///    "verdict"
    ///  ],
    ///  "properties": {
    ///    "at": {
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "effective": {
    ///      "type": "boolean"
    ///    },
    ///    "evaluator": {
    ///      "$ref": "#/components/schemas/Actor"
    ///    },
    ///    "id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "independent": {
    ///      "type": "boolean"
    ///    },
    ///    "occurrence_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "reason": {
    ///      "type": "string"
    ///    },
    ///    "results": {
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/CriterionResult"
    ///      }
    ///    },
    ///    "review_request_id": {
    ///      "description": "Supervisor review opened because a gap prevents a conclusion.",
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "supersedes_id": {
    ///      "type": "string",
    ///      "format": "uuid"
    ///    },
    ///    "task_revision": {
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "useful": {
    ///      "description": "Explicit answer only. Omission means no usefulness rating on this verdict.",
    ///      "type": "boolean"
    ///    },
    ///    "verdict": {
    ///      "$ref": "#/components/schemas/VerdictKind"
    ///    }
    ///  }
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    pub struct Verdict {
        pub at: ::chrono::DateTime<::chrono::offset::Utc>,
        pub effective: bool,
        pub evaluator: Actor,
        pub id: ::uuid::Uuid,
        pub independent: bool,
        pub occurrence_id: ::uuid::Uuid,
        pub reason: ::std::string::String,
        pub results: ::std::vec::Vec<CriterionResult>,
        ///Supervisor review opened because a gap prevents a conclusion.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub review_request_id: ::std::option::Option<::uuid::Uuid>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub supersedes_id: ::std::option::Option<::uuid::Uuid>,
        pub task_revision: i64,
        ///Explicit answer only. Omission means no usefulness rating on this verdict.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub useful: ::std::option::Option<bool>,
        pub verdict: VerdictKind,
    }
    impl ::std::convert::From<&Verdict> for Verdict {
        fn from(value: &Verdict) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "met",
    ///    "not_met",
    ///    "not_proven"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum VerdictKind {
        #[serde(rename = "met")]
        Met,
        #[serde(rename = "not_met")]
        NotMet,
        #[serde(rename = "not_proven")]
        NotProven,
    }
    impl ::std::convert::From<&Self> for VerdictKind {
        fn from(value: &VerdictKind) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for VerdictKind {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Met => f.write_str("met"),
                Self::NotMet => f.write_str("not_met"),
                Self::NotProven => f.write_str("not_proven"),
            }
        }
    }
    impl ::std::str::FromStr for VerdictKind {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "met" => Ok(Self::Met),
                "not_met" => Ok(Self::NotMet),
                "not_proven" => Ok(Self::NotProven),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for VerdictKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for VerdictKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for VerdictKind {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    ///When a seat checks the board. Independent of when work is due.
    ///{
    ///  "description": "When a seat checks the board. Independent of when work is due.",
    ///  "type": "object",
    ///  "required": [
    ///    "on_ready"
    ///  ],
    ///  "properties": {
    ///    "every_seconds": {
    ///      "description": "Also check on a fixed interval.",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "on_ready": {
    ///      "description": "Check when work becomes ready for this seat.",
    ///      "type": "boolean"
    ///    }
    ///  },
    ///  "additionalProperties": false
    ///}
    #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
    #[serde(deny_unknown_fields)]
    pub struct WakeRule {
        ///Also check on a fixed interval.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub every_seconds: ::std::option::Option<i64>,
        ///Check when work becomes ready for this seat.
        pub on_ready: bool,
    }
    impl ::std::convert::From<&WakeRule> for WakeRule {
        fn from(value: &WakeRule) -> Self {
            value.clone()
        }
    }
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "ready",
    ///    "timer",
    ///    "run_now"
    ///  ]
    ///}
    #[derive(
        ::serde::Deserialize,
        ::serde::Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd
    )]
    pub enum WakeTrigger {
        #[serde(rename = "ready")]
        Ready,
        #[serde(rename = "timer")]
        Timer,
        #[serde(rename = "run_now")]
        RunNow,
    }
    impl ::std::convert::From<&Self> for WakeTrigger {
        fn from(value: &WakeTrigger) -> Self {
            value.clone()
        }
    }
    impl ::std::fmt::Display for WakeTrigger {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Ready => f.write_str("ready"),
                Self::Timer => f.write_str("timer"),
                Self::RunNow => f.write_str("run_now"),
            }
        }
    }
    impl ::std::str::FromStr for WakeTrigger {
        type Err = self::error::ConversionError;
        fn from_str(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "ready" => Ok(Self::Ready),
                "timer" => Ok(Self::Timer),
                "run_now" => Ok(Self::RunNow),
                _ => Err("invalid value".into()),
            }
        }
    }
    impl ::std::convert::TryFrom<&str> for WakeTrigger {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &str,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<&::std::string::String> for WakeTrigger {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    impl ::std::convert::TryFrom<::std::string::String> for WakeTrigger {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
    /// Generation of default values for serde.
    pub mod defaults {
        pub(super) fn default_bool<const V: bool>() -> bool {
            V
        }
    }
}
#[derive(Clone, Debug)]
/**Client for AWF808 Cloud

The operations of an execution node and its sessions.

Version: 1.0*/
pub struct Client {
    pub(crate) baseurl: String,
    pub(crate) client: reqwest::Client,
}
impl Client {
    /// Create a new client.
    /// as well as port and a path stem if applicable.
    pub fn new(baseurl: &str) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let client = {
            let dur = ::std::time::Duration::from_secs(15u64);
            reqwest::ClientBuilder::new().connect_timeout(dur).timeout(dur)
        };
        #[cfg(target_arch = "wasm32")]
        let client = reqwest::ClientBuilder::new();
        Self::new_with_client(baseurl, client.build().unwrap())
    }
    /// Construct a new client with an existing `reqwest::Client`,
    /// allowing more control over its configuration.
    /// as well as port and a path stem if applicable.
    pub fn new_with_client(baseurl: &str, client: reqwest::Client) -> Self {
        Self {
            baseurl: baseurl.to_string(),
            client,
        }
    }
}
impl ClientInfo<()> for Client {
    fn api_version() -> &'static str {
        "1.0"
    }
    fn baseurl(&self) -> &str {
        self.baseurl.as_str()
    }
    fn client(&self) -> &reqwest::Client {
        &self.client
    }
    fn inner(&self) -> &() {
        &()
    }
}
impl ClientHooks<()> for &Client {}
#[allow(clippy::all)]
impl Client {
    /**Ask to register a worker. Expires after ten minutes

No credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/pairing-requests`

*/
    pub async fn request_pairing<'a>(
        &'a self,
        body: &'a types::RequestPairing,
    ) -> Result<ResponseValue<types::PairingRequested>, Error<types::Problem>> {
        let url = format!("{}/v1/pairing-requests", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "request_pairing",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Collect the node credential once, after confirmation

No credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/pairing-requests/{pairing_id}/redeem`

*/
    pub async fn redeem_pairing<'a>(
        &'a self,
        pairing_id: &'a ::uuid::Uuid,
        body: &'a types::RedeemPairing,
    ) -> Result<ResponseValue<types::PairingOutcome>, Error<types::Problem>> {
        let url = format!(
            "{}/v1/pairing-requests/{}/redeem", self.baseurl, encode_path(& pairing_id
            .to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "redeem_pairing",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Reconnect an existing registration and report capabilities

Node credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/node/connect`

*/
    pub async fn connect_node<'a>(
        &'a self,
        body: &'a types::ConnectNode,
    ) -> Result<ResponseValue<types::Node>, Error<types::Problem>> {
        let url = format!("{}/v1/node/connect", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "connect_node",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Report running sessions and collect launches

Node credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/node/poll`

*/
    pub async fn poll_node<'a>(
        &'a self,
        body: &'a types::PollNode,
    ) -> Result<ResponseValue<types::PollResult>, Error<types::Problem>> {
        let url = format!("{}/v1/node/poll", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "poll_node",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Store content by digest. Shares nothing

User or session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/blobs`

*/
    pub async fn upload_blob<'a, B: Into<reqwest::Body>>(
        &'a self,
        body: B,
    ) -> Result<ResponseValue<types::BlobStored>, Error<types::Problem>> {
        let url = format!("{}/v1/blobs", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .header(
                ::reqwest::header::CONTENT_TYPE,
                ::reqwest::header::HeaderValue::from_static("application/octet-stream"),
            )
            .body(body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "upload_blob",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Read the record of one version

User or session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/artifact-versions/{version_id}`

*/
    pub async fn get_artifact_version<'a>(
        &'a self,
        version_id: &'a ::uuid::Uuid,
    ) -> Result<ResponseValue<types::ArtifactVersion>, Error<types::Problem>> {
        let url = format!(
            "{}/v1/artifact-versions/{}", self.baseurl, encode_path(& version_id
            .to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_artifact_version",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Open one version under current access

User or session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/artifact-versions/{version_id}/content`

*/
    pub async fn read_artifact_version<'a>(
        &'a self,
        version_id: &'a ::uuid::Uuid,
    ) -> Result<ResponseValue<ByteStream>, Error<types::Problem>> {
        let url = format!(
            "{}/v1/artifact-versions/{}/content", self.baseurl, encode_path(& version_id
            .to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self.client.get(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "read_artifact_version",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::stream(response)),
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**get_tasks

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/agent/tasks`

*/
    pub async fn agent_get_tasks<'a>(
        &'a self,
        cursor: Option<&'a str>,
        limit: Option<i64>,
        seat_id: Option<&'a ::uuid::Uuid>,
        state: Option<types::OccurrenceState>,
    ) -> Result<ResponseValue<types::OccurrenceSummaryPage>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/tasks", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("cursor", &cursor))
            .query(&progenitor_client::QueryParam::new("limit", &limit))
            .query(&progenitor_client::QueryParam::new("seat_id", &seat_id))
            .query(&progenitor_client::QueryParam::new("state", &state))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_get_tasks",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**create_task

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/tasks`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn agent_create_task<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::AgentCreateTask,
    ) -> Result<
        ResponseValue<types::OccurrenceSummaryCommitted>,
        Error<types::Problem>,
    > {
        let url = format!("{}/v1/agent/tasks", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_create_task",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**get_task

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/agent/occurrences/{occurrence_id}`

*/
    pub async fn agent_get_task<'a>(
        &'a self,
        occurrence_id: &'a ::uuid::Uuid,
    ) -> Result<ResponseValue<types::Occurrence>, Error<types::Problem>> {
        let url = format!(
            "{}/v1/agent/occurrences/{}", self.baseurl, encode_path(& occurrence_id
            .to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_get_task",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**claim_task

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/claims`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn agent_claim_task<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::ClaimTask,
    ) -> Result<ResponseValue<types::ClaimGrantedCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/claims", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_claim_task",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**update_task

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/updates`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn agent_update_task<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::UpdateTask,
    ) -> Result<ResponseValue<types::TaskUpdatedCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/updates", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_update_task",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**request_decision

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/decision-requests`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn agent_request_decision<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::RequestDecision,
    ) -> Result<ResponseValue<types::DecisionRequestCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/decision-requests", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_request_decision",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**file_tool_request

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/tool-requests`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn agent_file_tool_request<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::ToolRequest,
    ) -> Result<
        ResponseValue<types::ManagementRequestCommitted>,
        Error<types::Problem>,
    > {
        let url = format!("{}/v1/agent/tool-requests", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_file_tool_request",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**file_skill_publish_request

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/skill-publish-requests`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn agent_file_skill_publish_request<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::SkillPublishRequest,
    ) -> Result<
        ResponseValue<types::ManagementRequestCommitted>,
        Error<types::Problem>,
    > {
        let url = format!("{}/v1/agent/skill-publish-requests", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_file_skill_publish_request",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Assemble authorized context for this session

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/agent/context`

*/
    pub async fn get_session_context<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::SessionContext>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/context", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_session_context",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Renew a live claim

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/lease`

*/
    pub async fn renew_lease<'a>(
        &'a self,
        body: &'a types::RenewLease,
    ) -> Result<ResponseValue<types::LeaseRenewed>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/lease", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "renew_lease",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Record that answers reached the worker

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/deliveries`

*/
    pub async fn acknowledge_delivery<'a>(
        &'a self,
        body: &'a types::Acknowledge,
    ) -> Result<ResponseValue<()>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/deliveries", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "acknowledge_delivery",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Record what a check that reached the board found

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/board-checks`

*/
    pub async fn record_board_check<'a>(
        &'a self,
        body: &'a types::BoardCheck,
    ) -> Result<ResponseValue<()>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/board-checks", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "record_board_check",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**End this session

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/end`

*/
    pub async fn end_session<'a>(
        &'a self,
        body: &'a types::EndSession,
    ) -> Result<ResponseValue<()>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/end", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "end_session",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Verify and promote private progress under the current claim

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/checkpoints`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn save_checkpoint<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::SaveCheckpoint,
    ) -> Result<ResponseValue<types::CheckpointCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/checkpoints", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "save_checkpoint",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Read this agent's last committed progress and anything newer

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/agent/occurrences/{occurrence_id}/checkpoint`

*/
    pub async fn restore_checkpoint<'a>(
        &'a self,
        occurrence_id: &'a ::uuid::Uuid,
    ) -> Result<ResponseValue<types::Restore>, Error<types::Problem>> {
        let url = format!(
            "{}/v1/agent/occurrences/{}/checkpoint", self.baseurl, encode_path(&
            occurrence_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "restore_checkpoint",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Open one file of this agent's checkpoint

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/agent/checkpoints/{checkpoint_id}/files/{digest}`

*/
    pub async fn read_checkpoint_file<'a>(
        &'a self,
        checkpoint_id: &'a ::uuid::Uuid,
        digest: &'a str,
    ) -> Result<ResponseValue<ByteStream>, Error<types::Problem>> {
        let url = format!(
            "{}/v1/agent/checkpoints/{}/files/{}", self.baseurl, encode_path(&
            checkpoint_id.to_string()), encode_path(& digest.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self.client.get(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "read_checkpoint_file",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::stream(response)),
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Publish an immutable version from a live claim

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/artifacts`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn publish_artifact<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::PublishArtifact,
    ) -> Result<ResponseValue<types::ArtifactVersionCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/artifacts", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "publish_artifact",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Record a consequential routine choice

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/choices`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn record_choice<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::RecordChoice,
    ) -> Result<ResponseValue<types::ChoiceCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/choices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "record_choice",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Keep a sourced fact, decision or procedure for later sessions

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/memories`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn save_memory<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::SaveMemory,
    ) -> Result<ResponseValue<types::MemoryCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/memories", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "save_memory",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Keep a private skill version

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/skills`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn save_private_skill<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::SavePrivateSkill,
    ) -> Result<ResponseValue<types::SkillVersionCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/skills", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "save_private_skill",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Write private guidance for the affected agent

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/learning-reports`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn save_coach_report<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::CoachReport,
    ) -> Result<ResponseValue<types::LearningReportCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/learning-reports", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "save_coach_report",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Check and record one read through a connection

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/tool-uses`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn use_tool<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::UseTool,
    ) -> Result<ResponseValue<types::ToolUseCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/tool-uses", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "use_tool",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Commit one possible external effect. The permit is released once

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/dispatches`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn dispatch_action<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::DispatchAction,
    ) -> Result<ResponseValue<types::DispatchCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/dispatches", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dispatch_action",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Record what the provider answered to a call

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/responses`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn record_response<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::RecordResponse,
    ) -> Result<ResponseValue<types::ExternalActionCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/responses", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "record_response",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**Attach independent evidence to an action. Cannot dispatch

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `POST` request to `/v1/agent/observations`

Arguments:
- `awf_request_id`: Stable identity of this intent. Repeat it after a lost reply.
- `body`
*/
    pub async fn agent_observe_action<'a>(
        &'a self,
        awf_request_id: &'a str,
        body: &'a types::RecordObservation,
    ) -> Result<ResponseValue<types::ExternalActionCommitted>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/observations", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(2usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        header_map.append("awf-request-id", awf_request_id.to_string().try_into()?);
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "agent_observe_action",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
    /**List actions this seat may reconcile

Session credential. Send `api-version` with the interface version the client was built for.

Sends a `GET` request to `/v1/agent/unresolved-actions`

*/
    pub async fn list_unresolved_actions<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::ExternalActionPage>, Error<types::Problem>> {
        let url = format!("{}/v1/agent/unresolved-actions", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map
            .append(
                ::reqwest::header::HeaderName::from_static("api-version"),
                ::reqwest::header::HeaderValue::from_static(Self::api_version()),
            );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_unresolved_actions",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            400u16..=499u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            500u16..=599u16 => {
                Err(Error::ErrorResponse(ResponseValue::from_response(response).await?))
            }
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
}
/// Items consumers will typically use such as the Client.
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::Client;
}

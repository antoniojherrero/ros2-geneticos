#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};




// Corresponds to msgs_control__srv__SimPID_Request

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SimPID_Request {

    // This member is not documented.
    #[allow(missing_docs)]
    pub kp: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ki: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub kd: f32,

}



impl Default for SimPID_Request {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SimPID_Request::default())
  }
}

impl rosidl_runtime_rs::Message for SimPID_Request {
  type RmwMsg = super::srv::rmw::SimPID_Request;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        kp: msg.kp,
        ki: msg.ki,
        kd: msg.kd,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      kp: msg.kp,
      ki: msg.ki,
      kd: msg.kd,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      kp: msg.kp,
      ki: msg.ki,
      kd: msg.kd,
    }
  }
}


// Corresponds to msgs_control__srv__SimPID_Response

// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub struct SimPID_Response {

    // This member is not documented.
    #[allow(missing_docs)]
    pub overshoot: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub d: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ess: f32,


    // This member is not documented.
    #[allow(missing_docs)]
    pub ts: f32,

}



impl Default for SimPID_Response {
  fn default() -> Self {
    <Self as rosidl_runtime_rs::Message>::from_rmw_message(super::srv::rmw::SimPID_Response::default())
  }
}

impl rosidl_runtime_rs::Message for SimPID_Response {
  type RmwMsg = super::srv::rmw::SimPID_Response;

  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> {
    match msg_cow {
      std::borrow::Cow::Owned(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
        overshoot: msg.overshoot,
        d: msg.d,
        ess: msg.ess,
        ts: msg.ts,
      }),
      std::borrow::Cow::Borrowed(msg) => std::borrow::Cow::Owned(Self::RmwMsg {
      overshoot: msg.overshoot,
      d: msg.d,
      ess: msg.ess,
      ts: msg.ts,
      })
    }
  }

  fn from_rmw_message(msg: Self::RmwMsg) -> Self {
    Self {
      overshoot: msg.overshoot,
      d: msg.d,
      ess: msg.ess,
      ts: msg.ts,
    }
  }
}






#[link(name = "msgs_control__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_service_type_support_handle__msgs_control__srv__SimPID() -> *const std::ffi::c_void;
}

// Corresponds to msgs_control__srv__SimPID
#[allow(missing_docs, non_camel_case_types)]
pub struct SimPID;

impl rosidl_runtime_rs::Service for SimPID {
    type Request = SimPID_Request;
    type Response = SimPID_Response;

    fn get_type_support() -> *const std::ffi::c_void {
        // SAFETY: No preconditions for this function.
        unsafe { rosidl_typesupport_c__get_service_type_support_handle__msgs_control__srv__SimPID() }
    }
}



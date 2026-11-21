#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};



#[link(name = "msgs_control__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__msgs_control__srv__SimPID_Request() -> *const std::ffi::c_void;
}

#[link(name = "msgs_control__rosidl_generator_c")]
extern "C" {
    fn msgs_control__srv__SimPID_Request__init(msg: *mut SimPID_Request) -> bool;
    fn msgs_control__srv__SimPID_Request__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SimPID_Request>, size: usize) -> bool;
    fn msgs_control__srv__SimPID_Request__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SimPID_Request>);
    fn msgs_control__srv__SimPID_Request__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SimPID_Request>, out_seq: *mut rosidl_runtime_rs::Sequence<SimPID_Request>) -> bool;
}

// Corresponds to msgs_control__srv__SimPID_Request
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !msgs_control__srv__SimPID_Request__init(&mut msg as *mut _) {
        panic!("Call to msgs_control__srv__SimPID_Request__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SimPID_Request {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { msgs_control__srv__SimPID_Request__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { msgs_control__srv__SimPID_Request__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { msgs_control__srv__SimPID_Request__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SimPID_Request {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SimPID_Request where Self: Sized {
  const TYPE_NAME: &'static str = "msgs_control/srv/SimPID_Request";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__msgs_control__srv__SimPID_Request() }
  }
}


#[link(name = "msgs_control__rosidl_typesupport_c")]
extern "C" {
    fn rosidl_typesupport_c__get_message_type_support_handle__msgs_control__srv__SimPID_Response() -> *const std::ffi::c_void;
}

#[link(name = "msgs_control__rosidl_generator_c")]
extern "C" {
    fn msgs_control__srv__SimPID_Response__init(msg: *mut SimPID_Response) -> bool;
    fn msgs_control__srv__SimPID_Response__Sequence__init(seq: *mut rosidl_runtime_rs::Sequence<SimPID_Response>, size: usize) -> bool;
    fn msgs_control__srv__SimPID_Response__Sequence__fini(seq: *mut rosidl_runtime_rs::Sequence<SimPID_Response>);
    fn msgs_control__srv__SimPID_Response__Sequence__copy(in_seq: &rosidl_runtime_rs::Sequence<SimPID_Response>, out_seq: *mut rosidl_runtime_rs::Sequence<SimPID_Response>) -> bool;
}

// Corresponds to msgs_control__srv__SimPID_Response
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]


// This struct is not documented.
#[allow(missing_docs)]

#[allow(non_camel_case_types)]
#[repr(C)]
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
    unsafe {
      let mut msg = std::mem::zeroed();
      if !msgs_control__srv__SimPID_Response__init(&mut msg as *mut _) {
        panic!("Call to msgs_control__srv__SimPID_Response__init() failed");
      }
      msg
    }
  }
}

impl rosidl_runtime_rs::SequenceAlloc for SimPID_Response {
  fn sequence_init(seq: &mut rosidl_runtime_rs::Sequence<Self>, size: usize) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { msgs_control__srv__SimPID_Response__Sequence__init(seq as *mut _, size) }
  }
  fn sequence_fini(seq: &mut rosidl_runtime_rs::Sequence<Self>) {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { msgs_control__srv__SimPID_Response__Sequence__fini(seq as *mut _) }
  }
  fn sequence_copy(in_seq: &rosidl_runtime_rs::Sequence<Self>, out_seq: &mut rosidl_runtime_rs::Sequence<Self>) -> bool {
    // SAFETY: This is safe since the pointer is guaranteed to be valid/initialized.
    unsafe { msgs_control__srv__SimPID_Response__Sequence__copy(in_seq, out_seq as *mut _) }
  }
}

impl rosidl_runtime_rs::Message for SimPID_Response {
  type RmwMsg = Self;
  fn into_rmw_message(msg_cow: std::borrow::Cow<'_, Self>) -> std::borrow::Cow<'_, Self::RmwMsg> { msg_cow }
  fn from_rmw_message(msg: Self::RmwMsg) -> Self { msg }
}

impl rosidl_runtime_rs::RmwMessage for SimPID_Response where Self: Sized {
  const TYPE_NAME: &'static str = "msgs_control/srv/SimPID_Response";
  fn get_type_support() -> *const std::ffi::c_void {
    // SAFETY: No preconditions for this function.
    unsafe { rosidl_typesupport_c__get_message_type_support_handle__msgs_control__srv__SimPID_Response() }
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



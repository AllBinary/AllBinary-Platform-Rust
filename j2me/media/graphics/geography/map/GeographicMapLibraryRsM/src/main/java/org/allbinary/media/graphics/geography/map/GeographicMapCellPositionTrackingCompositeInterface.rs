// Generated Code Do Not Modify
// package org.allbinary.media.graphics.geography.map
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::GeographicMapCellPositionTracking::GeographicMapCellPositionTracking;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait GeographicMapCellPositionTrackingCompositeInterface: std::any::Any + crate::java::lang::Object::JavaObjectToString {
    

    fn getGeographicMapCellPositionTracking(&mut self) -> Option<Rc<RefCell<GeographicMapCellPositionTracking>>>;
}



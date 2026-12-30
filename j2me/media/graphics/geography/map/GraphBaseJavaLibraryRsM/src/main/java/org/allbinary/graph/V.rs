// Generated Code Do Not Modify
// package org.allbinary.graph
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct V {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of V
impl crate::java::lang::JavaCycles::JavaTrace for V {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl V {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getId(&mut self) -> i32 {
        return 0;
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait VDyn: std::any::Any {
    fn as_V(&self) -> &V;
    fn as_V_mut(&mut self) -> &mut V;
    fn getId(&mut self) -> i32 { V::getId(self.as_V_mut()) }
}
impl VDyn for V {
    fn as_V(&self) -> &V { self }
    fn as_V_mut(&mut self) -> &mut V { self }
}



// 
// To change this license header, choose License Headers in Project Properties. 
// To change this template file, choose Tools | Templates 
// and open the template in the editor.  
// Generated Code Do Not Modify
// package org.allbinary.input.motion.button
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

pub struct TouchButtonResource {
    pub RESOURCE: String,
    pub HINT: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchButtonResource
impl crate::java::lang::JavaCycles::JavaTrace for TouchButtonResource {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl TouchButtonResource {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut resource: String, mut hint: String) -> Self {
        let mut this = Self {
            RESOURCE: String::new(),
            HINT: String::new(),
        };
        this.RESOURCE = resource.clone();
        this.HINT = hint.clone();
        this
    }

    pub fn new(mut resource: String, mut hint: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(resource, hint))))
    }
}
pub trait TouchButtonResourceDyn: std::any::Any {
    fn as_TouchButtonResource(&self) -> &TouchButtonResource;
    fn as_TouchButtonResource_mut(&mut self) -> &mut TouchButtonResource;
}
impl TouchButtonResourceDyn for TouchButtonResource {
    fn as_TouchButtonResource(&self) -> &TouchButtonResource { self }
    fn as_TouchButtonResource_mut(&mut self) -> &mut TouchButtonResource { self }
}



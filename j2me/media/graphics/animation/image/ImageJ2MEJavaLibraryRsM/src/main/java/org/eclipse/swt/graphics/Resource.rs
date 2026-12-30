// Generated Code Do Not Modify
// package org.eclipse.swt.graphics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() }
    };
}

pub struct Resource {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Resource
impl crate::java::lang::JavaCycles::JavaTrace for Resource {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl Resource {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java default constructor on the object (base default constructor and field initializers)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    pub fn dispose(&mut self) {
    }
    

    pub fn isDisposed(&mut self) -> bool {
        return false;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Resource ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::eclipse::swt::graphics::Resource::ResourceDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Resource::ResourceDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait ResourceDyn: std::any::Any {
    fn as_Resource(&self) -> &Resource;
    fn as_Resource_mut(&mut self) -> &mut Resource;
    fn dispose(&mut self) { Resource::dispose(self.as_Resource_mut()) }
    fn isDisposed(&mut self) -> bool { Resource::isDisposed(self.as_Resource_mut()) }
}
impl ResourceDyn for Resource {
    fn as_Resource(&self) -> &Resource { self }
    fn as_Resource_mut(&mut self) -> &mut Resource { self }
}



// Generated Code Do Not Modify
// package org.allbinary.graph
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct E {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of E
impl crate::java::lang::JavaCycles::JavaTrace for E {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static E_e: crate::JavaStatic<Option<Rc<RefCell<dyn EDyn>>>> = crate::JavaStatic::new(|| E::new().map(|reference| reference as Rc<RefCell<dyn EDyn>>));

impl E {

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
    

    pub fn newInstance(&mut self) -> Option<Rc<RefCell<dyn EDyn>>> {
        return E_e.with(Clone::clone).clone();
    }
}
pub trait EDyn: std::any::Any {
    fn as_E(&self) -> &E;
    fn as_E_mut(&mut self) -> &mut E;
    fn newInstance(&mut self) -> Option<Rc<RefCell<dyn EDyn>>> { E::newInstance(self.as_E_mut()) }
}
impl EDyn for E {
    fn as_E(&self) -> &E { self }
    fn as_E_mut(&mut self) -> &mut E { self }
}



//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.logic.util.visitor
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use super::VisitorInterface::VisitorInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Visitor {
    pub nullUtil: Option<Rc<RefCell<NullUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Visitor
impl crate::java::lang::JavaCycles::JavaTrace for Visitor {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.nullUtil, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.nullUtil);
    }
}

pub static Visitor_instance: crate::JavaStatic<Option<Rc<RefCell<dyn VisitorDyn>>>> = crate::JavaStatic::new(|| Visitor::new().map(|reference| reference as Rc<RefCell<dyn VisitorDyn>>));
impl VisitorInterface for Visitor {
    fn visit(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { Self::visit(self, anyType) }
}

impl Visitor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            nullUtil: None,
        };
        this.nullUtil = NullUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn visit(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        return ({ let java_field = jcall!(self.nullUtil).NULL_OBJECT.clone(); java_field }).clone();
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn VisitorDyn>>> {
        return Visitor_instance.with(Clone::clone).clone();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            nullUtil: None,
        }
    }
}
pub trait VisitorDyn: std::any::Any + crate::org::allbinary::logic::util::visitor::VisitorInterface::VisitorInterface {
    fn as_Visitor(&self) -> &Visitor;
    fn as_Visitor_mut(&mut self) -> &mut Visitor;
}
impl VisitorDyn for Visitor {
    fn as_Visitor(&self) -> &Visitor { self }
    fn as_Visitor_mut(&mut self) -> &mut Visitor { self }
}



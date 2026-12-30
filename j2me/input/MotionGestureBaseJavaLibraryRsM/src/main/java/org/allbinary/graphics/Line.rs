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
// package org.allbinary.graphics
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::GPoint::GPoint;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Line {
    pub p1: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub p2: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub deltaX: f64,
    pub deltaY: f64,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Line
impl crate::java::lang::JavaCycles::JavaTrace for Line {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.p1, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.p2, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.p1);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.p2);
    }
}


impl Line {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut p1: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>, mut p2: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> Self {
        let mut this = Self {
            p1: None,
            p2: None,
            deltaX: 0.0,
            deltaY: 0.0,
        };
        this.p1 = { let java_value = (({ let java_field = jcall!(PointFactory::PointFactory::getInstance()).ZERO_ZERO.clone(); java_field })).clone(); java_value }.clone();
        this.p2 = this.p1.clone();
        { let java_arguments = (p1.clone(),); this.setP1(java_arguments.0) };
        { let java_arguments = (p2.clone(),); this.setP2(java_arguments.0) };
        this
    }

    pub fn new(mut p1: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>, mut p2: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(p1, p2))))
    }
    

    pub fn getGradient(&mut self) -> f64 {
        return ({ let java_value = self.getDeltaY(); java_value }) / self.getDeltaX();
    }
    

    pub fn update(&mut self) {
        self.deltaX = { let java_value = (({ let java_value = ((jcall!(self.getP1()).getX()) as f64); java_value }) - ({ let java_value = ((jcall!(self.getP2()).getX()) as f64); java_value })).clone(); java_value };
        self.deltaY = { let java_value = (({ let java_value = ((jcall!(self.getP1()).getY()) as f64); java_value }) - ({ let java_value = ((jcall!(self.getP2()).getY()) as f64); java_value })).clone(); java_value };
    }
    

    pub fn getDeltaX(&mut self) -> f64 {
        return self.deltaX.clone();
    }
    

    pub fn getDeltaY(&mut self) -> f64 {
        return self.deltaY.clone();
    }
    

    pub fn getP1(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return self.p1.clone();
    }
    

    pub fn getP2(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return self.p2.clone();
    }
    

    pub fn setP1(&mut self, mut p1: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) {
        self.p1 = p1.clone();
        self.update();
    }
    

    pub fn setP2(&mut self, mut p2: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) {
        self.p2 = p2.clone();
        self.update();
    }
}


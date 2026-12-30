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
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use super::GPoint::GPoint;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Rectangle {
    pub point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>,
    pub width: i32,
    pub height: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Rectangle
impl crate::java::lang::JavaCycles::JavaTrace for Rectangle {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.point, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.point);
    }
}


impl Rectangle {
    

    pub fn new_struct(mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>, mut width: i32, mut height: i32) -> Self {
        let mut this = Self {
            point: None,
            width: 0,
            height: 0,
        };
        this.point = point.clone();
        this.width = width.clone();
        this.height = height.clone();
        this
    }

    pub fn new(mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>, mut width: i32, mut height: i32) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(point, width, height))))
    }
    

    pub fn getPoint(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>> {
        return self.point.clone();
    }
    

    pub fn setPoint(&mut self, mut point: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::GPoint::GPointDyn>>>) {
        self.point = point.clone();
    }
    

    pub fn getMaxX(&mut self) -> i32 {
        return jcall!(self.point).getX() + self.width;
    }
    

    pub fn getMaxY(&mut self) -> i32 {
        return jcall!(self.point).getY() + self.height;
    }
    

    pub fn getWidth(&mut self) -> i32 {
        return self.width.clone();
    }
    

    pub fn setWidth(&mut self, mut width: i32) {
        self.width = width.clone();
    }
    

    pub fn getHeight(&mut self) -> i32 {
        return self.height.clone();
    }
    

    pub fn setHeight(&mut self, mut height: i32) {
        self.height = height.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append({ let java_argument = jcall!(self.getPoint()).toString(); java_argument });
        jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(CommonLabels::getInstance()).WIDTH_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(self.getWidth());
        jcall!(stringBuffer).append(({ let java_field = jcall!(CommonSeps::getInstance()).SPACE.clone(); java_field }).clone());
        jcall!(stringBuffer).append(({ let java_field = jcall!(CommonLabels::getInstance()).HEIGHT_LABEL.clone(); java_field }).clone());
        jcall!(stringBuffer).appendint(self.getHeight());
        jcall!(stringBuffer).append(String::from(" MaxX: "));
        jcall!(stringBuffer).appendint(self.getMaxX());
        jcall!(stringBuffer).append(String::from(" MaxY: "));
        jcall!(stringBuffer).appendint(self.getMaxY());
        return jcall!(stringBuffer).toString();
    }
}


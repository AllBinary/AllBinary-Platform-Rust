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
// package org.allbinary.graphics.paint
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use super::LocationPaintable::LocationPaintable;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct NullLocationPaintable {
    pub base: LocationPaintable,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of NullLocationPaintable
impl crate::java::lang::JavaCycles::JavaTrace for NullLocationPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}

pub static NullLocationPaintable_instanceC: crate::JavaStatic<Option<Rc<RefCell<NullLocationPaintable>>>> = crate::JavaStatic::new(|| NullLocationPaintable::new());

impl NullLocationPaintable {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: LocationPaintable::new_struct(),
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<NullLocationPaintable>>> {
        return NullLocationPaintable_instanceC.with(Clone::clone).clone();
    }
}
impl std::ops::Deref for NullLocationPaintable {
    type Target = LocationPaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for NullLocationPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::paint::LocationPaintable::LocationPaintableDyn for NullLocationPaintable {
    fn as_LocationPaintable(&self) -> &crate::org::allbinary::graphics::paint::LocationPaintable::LocationPaintable { &self.base }
    fn as_LocationPaintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::LocationPaintable::LocationPaintable { &mut self.base }
}
impl crate::org::allbinary::graphics::paint::LocationPaintableInterface::LocationPaintableInterface for NullLocationPaintable {
    fn paintXY(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, p2: i32, p3: i32) { crate::org::allbinary::graphics::paint::LocationPaintable::LocationPaintable::paintXY(crate::org::allbinary::graphics::paint::LocationPaintable::LocationPaintableDyn::as_LocationPaintable_mut(self), p1, p2, p3) }
}



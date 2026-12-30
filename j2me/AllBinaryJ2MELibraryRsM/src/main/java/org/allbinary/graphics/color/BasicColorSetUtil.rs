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
// package org.allbinary.graphics.color
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use super::BasicColor::BasicColor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicColorSetUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicColorSetUtil
impl crate::java::lang::JavaCycles::JavaTrace for BasicColorSetUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static BasicColorSetUtil_instance: crate::JavaStatic<Option<Rc<RefCell<dyn BasicColorSetUtilDyn>>>> = crate::JavaStatic::new(|| BasicColorSetUtil::new().map(|reference| reference as Rc<RefCell<dyn BasicColorSetUtilDyn>>));

impl BasicColorSetUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn BasicColorSetUtilDyn>>> {
        return BasicColorSetUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn setBasicColorP(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) {
        jcall!(graphics).setColor(jcall!(basicColor).intValue());
    }
    

    pub fn setBasicColorP3(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut value: i32) {
        jcall!(graphics).setColor(value.clone());
    }
}
pub trait BasicColorSetUtilDyn: std::any::Any {
    fn as_BasicColorSetUtil(&self) -> &BasicColorSetUtil;
    fn as_BasicColorSetUtil_mut(&mut self) -> &mut BasicColorSetUtil;
    fn setBasicColorP(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>) { BasicColorSetUtil::setBasicColorP(self.as_BasicColorSetUtil_mut(), graphics, basicColor) }
    fn setBasicColorP3(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut basicColor: Option<Rc<RefCell<BasicColor>>>, mut value: i32) { BasicColorSetUtil::setBasicColorP3(self.as_BasicColorSetUtil_mut(), graphics, basicColor, value) }
}
impl BasicColorSetUtilDyn for BasicColorSetUtil {
    fn as_BasicColorSetUtil(&self) -> &BasicColorSetUtil { self }
    fn as_BasicColorSetUtil_mut(&mut self) -> &mut BasicColorSetUtil { self }
}



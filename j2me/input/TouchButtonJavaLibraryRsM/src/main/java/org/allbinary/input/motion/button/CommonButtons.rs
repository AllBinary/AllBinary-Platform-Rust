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
// package org.allbinary.input.motion.button
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct CommonButtons {
    pub STANDARD_BUTTON_SIZE: i32,
    pub NORMAL_BUTTON: Option<Rc<RefCell<Rectangle>>>,
    pub LARGE_BUTTON: Option<Rc<RefCell<Rectangle>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CommonButtons
impl crate::java::lang::JavaCycles::JavaTrace for CommonButtons {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NORMAL_BUTTON, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.LARGE_BUTTON, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NORMAL_BUTTON);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.LARGE_BUTTON);
    }
}

pub static CommonButtons_instance: crate::JavaStatic<Option<Rc<RefCell<CommonButtons>>>> = crate::JavaStatic::new(|| CommonButtons::new());

impl CommonButtons {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<CommonButtons>>> {
        return CommonButtons_instance.with(Clone::clone).clone();
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            STANDARD_BUTTON_SIZE: 0,
            NORMAL_BUTTON: None,
            LARGE_BUTTON: None,
        };
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        let mut commonButtonSize: i32 = 128;
        while commonButtonSize > 64 {
            let mut totalColumns: i32 = jcall!(displayInfo).getLastWidth() / commonButtonSize;
            let mut totalRows: i32 = jcall!(displayInfo).getLastHeight() / commonButtonSize;
            let mut max: i32 = totalColumns.clone();
            if totalRows > max {
                max = totalRows.clone();
            }
            if max > 9 {
                break;
            }
            commonButtonSize = commonButtonSize >> 1;
        }
        this.STANDARD_BUTTON_SIZE = commonButtonSize.clone();
        this.NORMAL_BUTTON = { let java_value = (Rectangle::new(({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field }).clone(), this.STANDARD_BUTTON_SIZE.clone(), this.STANDARD_BUTTON_SIZE.clone())).clone(); java_value };
        this.LARGE_BUTTON = { let java_value = (Rectangle::new(({ let java_field = jcall!(PointFactory::getInstance()).ZERO_ZERO.clone(); java_field }).clone(), this.STANDARD_BUTTON_SIZE << 1, this.STANDARD_BUTTON_SIZE << 1)).clone(); java_value };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
}


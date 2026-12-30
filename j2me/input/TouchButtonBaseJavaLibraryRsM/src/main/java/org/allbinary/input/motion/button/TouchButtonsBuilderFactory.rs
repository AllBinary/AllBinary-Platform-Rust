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
use super::BaseTouchInput::BaseTouchInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchButtonsBuilderFactory {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TouchButtonsBuilderFactory
impl crate::java::lang::JavaCycles::JavaTrace for TouchButtonsBuilderFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static TouchButtonsBuilderFactory_NO_TOUCH_BUTTON_BUILDER_FACTORY: crate::JavaStatic<Option<Rc<RefCell<dyn TouchButtonsBuilderFactoryDyn>>>> = crate::JavaStatic::new(|| TouchButtonsBuilderFactory::new().map(|reference| reference as Rc<RefCell<dyn TouchButtonsBuilderFactoryDyn>>));

impl TouchButtonsBuilderFactory {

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
    

    pub fn getInstance(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>> {
        return NoButtonsTouchInputFactory::NoButtonsTouchInputFactory::getInstance();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait TouchButtonsBuilderFactoryDyn: std::any::Any {
    fn as_TouchButtonsBuilderFactory(&self) -> &TouchButtonsBuilderFactory;
    fn as_TouchButtonsBuilderFactory_mut(&mut self) -> &mut TouchButtonsBuilderFactory;
    fn getInstance(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>> { TouchButtonsBuilderFactory::getInstance(self.as_TouchButtonsBuilderFactory_mut()) }
}
impl TouchButtonsBuilderFactoryDyn for TouchButtonsBuilderFactory {
    fn as_TouchButtonsBuilderFactory(&self) -> &TouchButtonsBuilderFactory { self }
    fn as_TouchButtonsBuilderFactory_mut(&mut self) -> &mut TouchButtonsBuilderFactory { self }
}



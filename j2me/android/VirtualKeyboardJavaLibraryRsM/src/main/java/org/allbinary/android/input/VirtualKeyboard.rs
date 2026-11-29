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
// package org.allbinary.android.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::input::event::VirtualKeyboardEvent::VirtualKeyboardEvent;
use crate::org::allbinary::logic::communication::log::ForcedLogUtil::ForcedLogUtil;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use crate::org::allbinary::logic::util::event::EventStrings::EventStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct VirtualKeyboard {
}

pub static VirtualKeyboard_NULL_VIRTUAL_KEYBOARD: crate::JavaStatic<Option<Rc<RefCell<dyn VirtualKeyboardDyn>>>> = crate::JavaStatic::new(|| VirtualKeyboard::new().map(|reference| reference as Rc<RefCell<dyn VirtualKeyboardDyn>>));

impl VirtualKeyboard {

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
    

    pub fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) {
        ForcedLogUtil::log(({ let java_field = jcall!(EventStrings::getInstance()).PERFORMANCE_MESSAGE.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())));
    }
    

    pub fn onVirtualKeyboardEvent(&mut self, mut virtualKeyboardEvent: Option<Rc<RefCell<VirtualKeyboardEvent>>>) {
    }
    

    pub fn forceHide(&mut self) {
    }
    

    pub fn hide(&mut self) {
    }
}
pub trait VirtualKeyboardDyn: std::any::Any {
    fn as_VirtualKeyboard(&self) -> &VirtualKeyboard;
    fn as_VirtualKeyboard_mut(&mut self) -> &mut VirtualKeyboard;
    fn onEvent(&mut self, mut eventObject: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { VirtualKeyboard::onEvent(self.as_VirtualKeyboard_mut(), eventObject) }
    fn onVirtualKeyboardEvent(&mut self, mut virtualKeyboardEvent: Option<Rc<RefCell<VirtualKeyboardEvent>>>) { VirtualKeyboard::onVirtualKeyboardEvent(self.as_VirtualKeyboard_mut(), virtualKeyboardEvent) }
    fn forceHide(&mut self) { VirtualKeyboard::forceHide(self.as_VirtualKeyboard_mut()) }
    fn hide(&mut self) { VirtualKeyboard::hide(self.as_VirtualKeyboard_mut()) }
}
impl VirtualKeyboardDyn for VirtualKeyboard {
    fn as_VirtualKeyboard(&self) -> &VirtualKeyboard { self }
    fn as_VirtualKeyboard_mut(&mut self) -> &mut VirtualKeyboard { self }
}



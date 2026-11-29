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
// package org.allbinary.logic.visual.dhtml.html.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::java::bool::BooleanFactory::BooleanFactory;
use super::HtmlValueInput::HtmlValueInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct HtmlRadioInput {
    pub base: HtmlValueInput,
    pub CHECKED: String,
}


impl HtmlRadioInput {
    

    pub fn new_struct(mut before: String, mut name: String, mut value: String, mut after: String) -> Self {
        let mut this = Self {
            base: HtmlValueInput::new_struct(before.clone(), ({ let java_field = jcall!(HtmlInputData::HtmlInputData::getInstance()).RADIO.clone(); java_field }).clone(), name.clone(), value.clone(), after.clone()),
            CHECKED: String::new(),
        };
        this.CHECKED = String::from("checked");
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut before: String, mut name: String, mut value: String, mut after: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(before, name, value, after))))
    }
    

    pub fn setSelected(&mut self) {
        { let java_arguments = (self.CHECKED.clone(), ({ let java_field = jcall!(BooleanFactory::getInstance()).TRUE_STRING.clone(); java_field }).clone(),); self.base.addAttribute(java_arguments.0, java_arguments.1) };
    }
}
impl std::ops::Deref for HtmlRadioInput {
    type Target = HtmlValueInput;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for HtmlRadioInput {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::visual::dhtml::html::input::HtmlInput::HtmlInputDyn for HtmlRadioInput {
    fn as_HtmlInput(&self) -> &crate::org::allbinary::logic::visual::dhtml::html::input::HtmlInput::HtmlInput { &self.base.base }
    fn as_HtmlInput_mut(&mut self) -> &mut crate::org::allbinary::logic::visual::dhtml::html::input::HtmlInput::HtmlInput { &mut self.base.base }
}
impl crate::org::allbinary::logic::visual::dhtml::html::input::HtmlValueInput::HtmlValueInputDyn for HtmlRadioInput {
    fn as_HtmlValueInput(&self) -> &crate::org::allbinary::logic::visual::dhtml::html::input::HtmlValueInput::HtmlValueInput { &self.base }
    fn as_HtmlValueInput_mut(&mut self) -> &mut crate::org::allbinary::logic::visual::dhtml::html::input::HtmlValueInput::HtmlValueInput { &mut self.base }
}
impl crate::org::allbinary::logic::visual::dhtml::html::HtmlTag::HtmlTagDyn for HtmlRadioInput {
    fn as_HtmlTag(&self) -> &crate::org::allbinary::logic::visual::dhtml::html::HtmlTag::HtmlTag { &self.base.base.base }
    fn as_HtmlTag_mut(&mut self) -> &mut crate::org::allbinary::logic::visual::dhtml::html::HtmlTag::HtmlTag { &mut self.base.base.base }
}



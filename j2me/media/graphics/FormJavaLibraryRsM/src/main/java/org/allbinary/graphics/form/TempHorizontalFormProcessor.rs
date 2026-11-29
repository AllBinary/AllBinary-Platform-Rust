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
// package org.allbinary.graphics.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::canvas::Processor::Processor;
use crate::java::lang::Exception::*;
use super::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct TempHorizontalFormProcessor {
    pub base: Processor,
    pub scrollCurrentSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn>>>,
}


impl TempHorizontalFormProcessor {
    

    pub fn new_struct(mut scrollCurrentSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn>>>) -> Self {
        let mut this = Self {
            base: Processor::new_struct(),
            scrollCurrentSelectionForm: None,
        };
        this.scrollCurrentSelectionForm = scrollCurrentSelectionForm.clone();
        this
    }

    pub fn new(mut scrollCurrentSelectionForm: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(scrollCurrentSelectionForm))))
    }
    

    // throws Exception
    pub fn process(&mut self) {
        jcall!(self.scrollCurrentSelectionForm).processTempHorizontalForm();
        jcall!(self.scrollCurrentSelectionForm).as_ScrollCurrentSelectionForm_mut().processor = Processor::getInstance();
    }
}
impl std::ops::Deref for TempHorizontalFormProcessor {
    type Target = Processor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TempHorizontalFormProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::canvas::Processor::ProcessorDyn for TempHorizontalFormProcessor {
    fn as_Processor(&self) -> &crate::org::allbinary::canvas::Processor::Processor { &self.base }
    fn as_Processor_mut(&mut self) -> &mut crate::org::allbinary::canvas::Processor::Processor { &mut self.base }
    fn process(&mut self) { Self::process(self) }
}



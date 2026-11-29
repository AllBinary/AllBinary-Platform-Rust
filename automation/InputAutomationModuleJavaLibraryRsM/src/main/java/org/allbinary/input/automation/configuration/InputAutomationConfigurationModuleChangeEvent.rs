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
// package org.allbinary.input.automation.configuration
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::input::automation::module::configuration::InputAutomationModuleConfiguration::InputAutomationModuleConfiguration;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct InputAutomationConfigurationModuleChangeEvent {
    pub inputAutomationModuleConfiguration: Option<Rc<RefCell<InputAutomationModuleConfiguration>>>,
}


impl InputAutomationConfigurationModuleChangeEvent {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut inputAutomationModuleConfiguration: Option<Rc<RefCell<InputAutomationModuleConfiguration>>>) -> Self {
        let mut this = Self {
            inputAutomationModuleConfiguration: None,
        };
        this.setInputAutomationModuleConfiguration(inputAutomationModuleConfiguration.clone());
        this
    }

    pub fn new(mut inputAutomationModuleConfiguration: Option<Rc<RefCell<InputAutomationModuleConfiguration>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(inputAutomationModuleConfiguration))))
    }
    

    pub fn getInputAutomationModuleConfiguration(&mut self) -> Option<Rc<RefCell<InputAutomationModuleConfiguration>>> {
        return self.inputAutomationModuleConfiguration.clone();
    }
    

    pub fn setInputAutomationModuleConfiguration(&mut self, mut inputAutomationModuleConfiguration: Option<Rc<RefCell<InputAutomationModuleConfiguration>>>) {
        self.inputAutomationModuleConfiguration = inputAutomationModuleConfiguration.clone();
    }
}


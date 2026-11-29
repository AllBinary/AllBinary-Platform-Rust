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
// package org.allbinary.input.automation.actions.script.condition
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::input::automation::actions::script::ProfileActionScriptItemInterface::ProfileActionScriptItemInterface;
use crate::org::allbinary::input::automation::actions::script::ProfileActionScriptNodeInterface::ProfileActionScriptNodeInterface;
use crate::org::allbinary::input::automation::actions::script::condition::processors::ProfileActionScriptProcessorInterface::ProfileActionScriptProcessorInterface;
use crate::java::lang::Exception::*;
use super::CustomTreeNodeInterface::CustomTreeNodeInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub trait ProfileActionScriptConditionInterface: ProfileActionScriptNodeInterface + CustomTreeNodeInterface + ProfileActionScriptItemInterface {
    

    fn addProcessor(&mut self, profileActionProcessorInterface: Option<Rc<RefCell<dyn ProfileActionScriptProcessorInterface>>>);
    

    fn removeProcessor(&mut self, profileActionProcessorInterface: Option<Rc<RefCell<dyn ProfileActionScriptProcessorInterface>>>);
    

    // throws Exception
    fn shouldProcess(&mut self, frame: Option<i64>) -> bool;
}



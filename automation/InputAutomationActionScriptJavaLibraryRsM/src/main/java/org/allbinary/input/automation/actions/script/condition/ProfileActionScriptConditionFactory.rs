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
use crate::org::allbinary::data::tree::dom::DomSearchHelper::DomSearchHelper;
use crate::org::w3c::dom::Node::Node;
use crate::java::lang::Exception::*;
use super::ProfileActionScriptConditionInterface::ProfileActionScriptConditionInterface;
use super::AlwaysActionScriptCondition::AlwaysActionScriptCondition;
use super::TimeIntervalActionScriptCondition::TimeIntervalActionScriptCondition;
use super::ColorAtActionScriptCondition::ColorAtActionScriptCondition;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct ProfileActionScriptConditionFactory {
}


impl ProfileActionScriptConditionFactory {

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
    

    // throws Exception
    pub fn getInstance(mut node: Option<Rc<RefCell<Node>>>) -> Option<Rc<RefCell<dyn ProfileActionScriptConditionInterface>>> {
        let mut profileActionScriptConditionInterface: Option<Rc<RefCell<dyn ProfileActionScriptConditionInterface>>> = None;
        if DomSearchHelper::getNodeNoThrow(unsafe { crate::org::allbinary::input::automation::actions::script::condition::ColorAtActionScriptConditionData::ColorAtActionScriptConditionData_NAME.clone() }.clone(), jcall!(node).getChildNodes()).is_some() {
            profileActionScriptConditionInterface = ColorAtActionScriptCondition::new1(node.clone()).map(|reference| reference as Rc<RefCell<dyn ProfileActionScriptConditionInterface>>);
        } else if DomSearchHelper::getNodeNoThrow(unsafe { crate::org::allbinary::input::automation::actions::script::condition::TimeIntervalActionScriptConditionData::TimeIntervalActionScriptConditionData_NAME.clone() }.clone(), jcall!(node).getChildNodes()).is_some() {
            profileActionScriptConditionInterface = TimeIntervalActionScriptCondition::new1(node.clone()).map(|reference| reference as Rc<RefCell<dyn ProfileActionScriptConditionInterface>>);
        } else if DomSearchHelper::getNodeNoThrow(unsafe { crate::org::allbinary::input::automation::actions::script::condition::AlwaysActionScriptConditionData::AlwaysActionScriptConditionData_NAME.clone() }.clone(), jcall!(node).getChildNodes()).is_some() {
            profileActionScriptConditionInterface = AlwaysActionScriptCondition::new1(node.clone()).map(|reference| reference as Rc<RefCell<dyn ProfileActionScriptConditionInterface>>);
        }
        return profileActionScriptConditionInterface.clone();
    }
}


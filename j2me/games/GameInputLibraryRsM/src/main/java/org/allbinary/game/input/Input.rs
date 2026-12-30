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
// package org.allbinary.game.input
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct Input {
    pub id: i32,
    pub name: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Input
impl crate::java::lang::JavaCycles::JavaTrace for Input {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl Input {
    

    pub fn new_struct(mut id: i32, mut name: String) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(id, name);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut id: i32, mut name: String) {
        let this: &mut Self = self;
        this.name = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        { let java_arguments = (id.clone(),); crate::org::allbinary::game::input::Input::InputDyn::setId(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
        { let java_arguments = (name.clone(),); crate::org::allbinary::game::input::Input::InputDyn::setName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this), java_arguments.0) };
    }

    pub fn new(mut id: i32, mut name: String) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(id, name);
        this
    }
    

    pub fn getId(&mut self) -> i32 {
        return self.id.clone();
    }
    

    pub fn setId(&mut self, mut key: i32) {
        self.id = key.clone();
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
    

    pub fn setName(&mut self, mut keyName: String) {
        self.name = keyName.clone();
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("Name: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::Input::InputDyn::getName(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(String::from(" Id: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::Input::InputDyn::getId(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
        return jcall!(stringBuffer).toString();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " Input ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::Input::InputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            id: 0,
            name: String::new(),
        }
    }
}
pub trait InputDyn: std::any::Any {
    fn as_Input(&self) -> &Input;
    fn as_Input_mut(&mut self) -> &mut Input;
    fn getId(&mut self) -> i32 { Input::getId(self.as_Input_mut()) }
    fn setId(&mut self, mut key: i32) { Input::setId(self.as_Input_mut(), key) }
    fn getName(&mut self) -> String { Input::getName(self.as_Input_mut()) }
    fn setName(&mut self, mut keyName: String) { Input::setName(self.as_Input_mut(), keyName) }
    fn toString(&mut self) -> String { Input::toString(self.as_Input_mut()) }
}
impl InputDyn for Input {
    fn as_Input(&self) -> &Input { self }
    fn as_Input_mut(&mut self) -> &mut Input { self }
}



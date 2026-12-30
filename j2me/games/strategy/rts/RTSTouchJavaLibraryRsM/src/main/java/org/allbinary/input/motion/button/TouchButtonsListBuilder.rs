// 
// AllBinary Open License Version 1 
// Copyright (c) 2007 AllBinary 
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
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use super::BaseTouchInput::BaseTouchInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TouchButtonsListBuilder {
    pub base: BaseTouchInput,
    pub baseTouchInputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}


impl TouchButtonsListBuilder {

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BaseTouchInput::new_struct(),
            baseTouchInputList: None,
        };
        this.baseTouchInputList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn addList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.baseTouchInputList)) };
        let mut baseTouchInput: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>> = None;
        for index in (0..size) {
            baseTouchInput = { let java_value = ({ let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.baseTouchInputList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInput>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>) }) }).clone(); java_value };
            { let java_receiver = list.clone(); let java_arguments = ({ let java_argument = { let java_arguments = (); crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn::getList(jcall!(baseTouchInput)) }; java_argument },); jcall!(java_receiver).addAllList(java_arguments.0); };
        }
    }
    

    pub fn add(&mut self, mut baseTouchInput: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>>) {
        { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(baseTouchInput.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.baseTouchInputList), java_arguments.0) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TouchButtonsListBuilder BaseTouchInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::motion::button::TouchButtonsListBuilder::TouchButtonsListBuilderDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::TouchButtonsListBuilder::TouchButtonsListBuilderDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TouchButtonsListBuilder BaseTouchInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>));
        }
        this
    }
}
impl std::ops::Deref for TouchButtonsListBuilder {
    type Target = BaseTouchInput;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TouchButtonsListBuilder {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait TouchButtonsListBuilderDyn: crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn {
    fn as_TouchButtonsListBuilder(&self) -> &TouchButtonsListBuilder;
    fn as_TouchButtonsListBuilder_mut(&mut self) -> &mut TouchButtonsListBuilder;
    fn addList(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { TouchButtonsListBuilder::addList(self.as_TouchButtonsListBuilder_mut(), list) }
    fn add(&mut self, mut baseTouchInput: Option<Rc<RefCell<dyn crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn>>>) { TouchButtonsListBuilder::add(self.as_TouchButtonsListBuilder_mut(), baseTouchInput) }
}
impl TouchButtonsListBuilderDyn for TouchButtonsListBuilder {
    fn as_TouchButtonsListBuilder(&self) -> &TouchButtonsListBuilder { self }
    fn as_TouchButtonsListBuilder_mut(&mut self) -> &mut TouchButtonsListBuilder { self }
}

impl crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInputDyn for TouchButtonsListBuilder {
    fn as_BaseTouchInput(&self) -> &crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInput { &self.base }
    fn as_BaseTouchInput_mut(&mut self) -> &mut crate::org::allbinary::input::motion::button::BaseTouchInput::BaseTouchInput { &mut self.base }
}



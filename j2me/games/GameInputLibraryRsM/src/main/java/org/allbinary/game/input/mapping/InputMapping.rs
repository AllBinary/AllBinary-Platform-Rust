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
// package org.allbinary.game.input.mapping
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::game::input::Input::Input;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::java::lang::Exception::*;
use super::InputToGameKeyMapping::InputToGameKeyMapping;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct InputMapping {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub mappedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of InputMapping
impl crate::java::lang::JavaCycles::JavaTrace for InputMapping {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.logUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.mappedList, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.logUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.mappedList);
    }
}


impl InputMapping {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            hashtable: None,
            mappedList: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.hashtable = jcall!(StdUtil::getInstance()).createHashtable();
        this.mappedList = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getTotalMapped(&mut self) -> i32 {
        return jcall!(self.hashtable).size();
    }
    

    pub fn isDefaultNew(&mut self) -> bool {
        return false;
    }
    

    pub fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> {
        return InputToGameKeyMapping::getNullInstance();
    }
    

    pub fn removeAll(&mut self) {
        jcall!(self.hashtable).clear();
        jcall!(self.mappedList).clear();
    }
    

    pub fn remove(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>, mut mappedToInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        let mut stringUtil: Option<Rc<RefCell<StringUtil>>> = StringUtil::getInstance();
        { let java_receiver = stringBuffer.clone(); let java_arguments = (({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone(),); jcall!(java_receiver).append(java_arguments.0); };
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(input.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        jcall!(stringBuffer).append(String::from(" == "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("InputMapping::remove"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (input.clone(),); crate::org::allbinary::game::input::mapping::InputMapping::InputMappingDyn::getMappedInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::InputMapping::InputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        if jcall!(list).contains(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone())) {
            jcall!(list).remove(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone()));
            jcall!(self.mappedList).remove(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone()));
            { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            jcall!(stringBuffer).append(String::from("Removed: "));
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(input.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            jcall!(stringBuffer).append(String::from(" == "));
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("InputMapping::remove"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        } else {
            { let java_receiver = stringBuffer.clone(); let java_arguments = (0, jcall!(stringBuffer).length(),); jcall!(java_receiver).delete(java_arguments.0, java_arguments.1); };
            jcall!(stringBuffer).append(String::from("Not Deleted: "));
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(input.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            jcall!(stringBuffer).append(String::from(" == "));
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(stringUtil).toString(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone())); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("InputMapping::remove"),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
        }
    }
    

    // throws Exception
    pub fn addMapping(&mut self, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) {
        panic!("{:?}", format!("{}: {:?}", "Exception", (({ let java_field = jcall!(self.commonStrings).NOT_IMPLEMENTED.clone(); java_field }).clone())));
    }
    

    pub fn add(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>, mut mappedToInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) {
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (input.clone(),); crate::org::allbinary::game::input::mapping::InputMapping::InputMappingDyn::getMappedInput(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::mapping::InputMapping::InputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        if !jcall!(list).contains(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone())) {
            jcall!(list).add(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone()));
            jcall!(self.mappedList).add(crate::java::lang::JavaSelf::java_box_reference(mappedToInput.clone()));
        }
    }
    

    pub fn isMapped(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        return jcall!(self.mappedList).contains(crate::java::lang::JavaSelf::java_box_reference(input.clone()));
    }
    

    pub fn getMappedInput(&mut self, mut id: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut mappingInputCanBeNullList: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(self.hashtable).get(crate::java::lang::JavaSelf::java_box_reference(id.clone()));
        if crate::java::lang::JavaSelf::java_is_null(&(mappingInputCanBeNullList)) {
            let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
            jcall!(self.hashtable).put(crate::java::lang::JavaSelf::java_box_reference(id.clone()), crate::java::lang::JavaSelf::java_box_reference(list.clone()));
            return list.clone();
        }
        return { let erased = (mappingInputCanBeNullList).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) };
    }
    

    pub fn getHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        return self.hashtable.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " InputMapping ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::mapping::InputMapping::InputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::InputMapping::InputMappingDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            logUtil: None,
            commonStrings: None,
            hashtable: None,
            mappedList: None,
        }
    }
}
pub trait InputMappingDyn: std::any::Any {
    fn as_InputMapping(&self) -> &InputMapping;
    fn as_InputMapping_mut(&mut self) -> &mut InputMapping;
    fn getTotalMapped(&mut self) -> i32 { InputMapping::getTotalMapped(self.as_InputMapping_mut()) }
    fn isDefaultNew(&mut self) -> bool { InputMapping::isDefaultNew(self.as_InputMapping_mut()) }
    fn getDefault(&mut self) -> Option<Rc<RefCell<InputToGameKeyMapping>>> { InputMapping::getDefault(self.as_InputMapping_mut()) }
    fn removeAll(&mut self) { InputMapping::removeAll(self.as_InputMapping_mut()) }
    fn remove(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>, mut mappedToInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) { InputMapping::remove(self.as_InputMapping_mut(), input, mappedToInput) }
    fn addMapping(&mut self, mut inputToGameKeyMapping: Option<Rc<RefCell<InputToGameKeyMapping>>>) { InputMapping::addMapping(self.as_InputMapping_mut(), inputToGameKeyMapping) }
    fn add(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>, mut mappedToInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) { InputMapping::add(self.as_InputMapping_mut(), input, mappedToInput) }
    fn isMapped(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { InputMapping::isMapped(self.as_InputMapping_mut(), input) }
    fn getMappedInput(&mut self, mut id: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { InputMapping::getMappedInput(self.as_InputMapping_mut(), id) }
    fn getHashtable(&mut self) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> { InputMapping::getHashtable(self.as_InputMapping_mut()) }
}
impl InputMappingDyn for InputMapping {
    fn as_InputMapping(&self) -> &InputMapping { self }
    fn as_InputMapping_mut(&mut self) -> &mut InputMapping { self }
}



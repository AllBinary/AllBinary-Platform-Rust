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
use crate::org::allbinary::game::configuration::persistance::GamePersistanceStrings::GamePersistanceStrings;
use crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping;
use crate::org::allbinary::input::motion::button::BasicTouchInputFactory::BasicTouchInputFactory;
use crate::org::allbinary::input::motion::gesture::TouchMotionGestureFactory::TouchMotionGestureFactory;
use crate::org::allbinary::input::motion::gesture::TrackballMotionGestureFactory::TrackballMotionGestureFactory;
use crate::org::allbinary::logic::system::security::licensing::AbeClientInformationInterface::AbeClientInformationInterface;
use crate::java::lang::Exception::*;
use super::Input::Input;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PCGameInputMapping {
    pub base: PersistentInputMapping,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of PCGameInputMapping
impl crate::java::lang::JavaCycles::JavaTrace for PCGameInputMapping {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
    }
}


impl PCGameInputMapping {
    

    pub fn new_struct() -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct();
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self) {
        let this: &mut Self = self;
    this.base.init_struct({ let java_argument = ({ let java_field = jcall!(GamePersistanceStrings::getInstance()).SAVED_INPUT_CONFIGURATION_RECORD_ID.clone(); java_field }).clone(); java_argument });
        // super(...) is in the struct literal above
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct();
        this
    }
    

    // throws Exception
    pub fn init(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) {
        jcall!(self.logUtil).putF(({ let java_field = jcall!(self.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).INIT.clone(); java_field }).clone());
        PCKeyFactory::PCKeyFactory::getInstance();
        TouchMotionGestureFactory::getInstance();
        TrackballMotionGestureFactory::getInstance();
        BasicTouchInputFactory::getInstance();
        { let java_arguments = (abeClientInformation.clone(),); self.base.init(java_arguments.0) };
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getTotalMapped(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } == 0; java_value }) || { let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::isDefaultNew(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) } {
            jcall!({ let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getInputMapping(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }).addMapping({ let java_argument = { let java_arguments = (); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::getDefault(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) }; java_argument });
            { let java_arguments = (abeClientInformation.clone(),); crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn::save(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        }
    }
    

    pub fn isDelete(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        if match (&input, &({ let java_field = jcall!(PCKeyFactory::PCKeyFactory::getInstance()).DEL.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn isSystemInput(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool {
        return false;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PCGameInputMapping PersistentInputMapping ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PCGameInputMapping::PCGameInputMappingDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PCGameInputMapping PersistentInputMapping ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: PersistentInputMapping::default_struct(),
        }
    }
}
impl std::ops::Deref for PCGameInputMapping {
    type Target = PersistentInputMapping;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PCGameInputMapping {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait PCGameInputMappingDyn: crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn {
    fn as_PCGameInputMapping(&self) -> &PCGameInputMapping;
    fn as_PCGameInputMapping_mut(&mut self) -> &mut PCGameInputMapping;
}
impl PCGameInputMappingDyn for PCGameInputMapping {
    fn as_PCGameInputMapping(&self) -> &PCGameInputMapping { self }
    fn as_PCGameInputMapping_mut(&mut self) -> &mut PCGameInputMapping { self }
}

impl crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMappingDyn for PCGameInputMapping {
    fn as_PersistentInputMapping(&self) -> &crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &self.base }
    fn as_PersistentInputMapping_mut(&mut self) -> &mut crate::org::allbinary::game::input::mapping::PersistentInputMapping::PersistentInputMapping { &mut self.base }
    fn init(&mut self, mut abeClientInformation: Option<Rc<RefCell<dyn AbeClientInformationInterface>>>) { Self::init(self, abeClientInformation) }
    fn isDelete(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { Self::isDelete(self, input) }
    fn isSystemInput(&mut self, mut input: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::Input::InputDyn>>>) -> bool { Self::isSystemInput(self, input) }
}



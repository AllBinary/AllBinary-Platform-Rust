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
// package org.allbinary.game.terrain
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject;
use super::BasicTerrainInfo::BasicTerrainInfo;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TerrainEvent {
    pub base: AllBinaryEventObject,
    pub basicTerrainInfo: Option<Rc<RefCell<BasicTerrainInfo>>>,
}


impl TerrainEvent {
    

    pub fn new_struct(mut basicTerrainInfo: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(basicTerrainInfo);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut basicTerrainInfo: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        let this: &mut Self = self;
    this.base = AllBinaryEventObject::new_struct(basicTerrainInfo.clone());
        this.basicTerrainInfo = crate::org::allbinary::game::terrain::BasicTerrainInfo::BasicTerrainInfo_NULL_BASIC_TERRAIN_INFO.with(Clone::clone).clone();
        // super(...) is in the struct literal above
        { let java_arguments = (this.basicTerrainInfo.clone(),); this.setBasicTerrainInfo(java_arguments.0) };
    }

    pub fn new(mut basicTerrainInfo: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(basicTerrainInfo);
        this
    }
    

    pub fn toString(&mut self) -> String {
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        jcall!(stringBuffer).append(String::from("TerrainEvent: \n"));
        jcall!(stringBuffer).append(String::from("LayerInterface: "));
        { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(self.basicTerrainInfo).toString(); java_argument },); jcall!(java_receiver).append(java_arguments.0); };
        return jcall!(stringBuffer).toString();
    }
    

    pub fn getBasicTerrainInfo(&mut self) -> Option<Rc<RefCell<BasicTerrainInfo>>> {
        return self.basicTerrainInfo.clone();
    }
    

    pub fn setBasicTerrainInfo(&mut self, mut basicTerrainInfo: Option<Rc<RefCell<BasicTerrainInfo>>>) {
        self.basicTerrainInfo = basicTerrainInfo.clone();
    }
    

    pub fn setBasicTerrainInfoForCircularStaticPool(&mut self, mut basicTerrainInfo: Option<Rc<RefCell<BasicTerrainInfo>>>) {
        self.basicTerrainInfo = basicTerrainInfo.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TerrainEvent AllBinaryEventObject ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TerrainEvent AllBinaryEventObject ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: AllBinaryEventObject::default_struct(),
            basicTerrainInfo: None,
        }
    }
}
impl std::ops::Deref for TerrainEvent {
    type Target = AllBinaryEventObject;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TerrainEvent {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn for TerrainEvent {
    fn as_AllBinaryEventObject(&self) -> &crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &self.base }
    fn as_AllBinaryEventObject_mut(&mut self) -> &mut crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObject { &mut self.base }
}



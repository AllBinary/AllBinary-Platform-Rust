// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary.media.graphics.geography.map.platform
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use crate::Enumeration;
use super::*;
// use crate::java::util::Enumeration::Enumeration;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellType;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::EnumerationUtil::EnumerationUtil;
use super::BasicPlatormGeographicMapCellType::BasicPlatormGeographicMapCellType;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicPlatormGeographicMapCellTypeFactory {
    pub base: GeographicMapCellTypeFactory,
    pub enumerationUtil: Option<Rc<RefCell<EnumerationUtil>>>,
    pub BLOCK_CELL_TYPE: Option<Rc<RefCell<BasicPlatormGeographicMapCellType>>>,
    pub JUMP_THRU_CELL_TYPE: Option<Rc<RefCell<BasicPlatormGeographicMapCellType>>>,
    pub LADDER_CELL_TYPE: Option<Rc<RefCell<BasicPlatormGeographicMapCellType>>>,
    pub maxTileId: i32,
}


impl BasicPlatormGeographicMapCellTypeFactory {
    

    pub fn new_struct(mut tileTypeToTileIdsMap: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut maxTileId: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(tileTypeToTileIdsMap, maxTileId);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut tileTypeToTileIdsMap: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut maxTileId: i32) {
        let this: &mut Self = self;
    this.base = GeographicMapCellTypeFactory::new_struct();
        this.enumerationUtil = EnumerationUtil::getInstance();
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        jcall!(this.logUtil).putF(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone());
        this.maxTileId = maxTileId.clone();
        GeographicMapCellType::new(0, 0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>);
        let mut BLOCK_CELL_TYPE: Option<Rc<RefCell<BasicPlatormGeographicMapCellType>>> = BasicPlatormGeographicMapCellType::createType(1);
        let mut JUMP_THRU_CELL_TYPE: Option<Rc<RefCell<BasicPlatormGeographicMapCellType>>> = BLOCK_CELL_TYPE.clone();
        let mut LADDER_CELL_TYPE: Option<Rc<RefCell<BasicPlatormGeographicMapCellType>>> = BLOCK_CELL_TYPE.clone();
        let mut PLATFORM: String = String::from("Platform");
        let mut JUMP_TRHU: String = String::from("JumpThru");
        let mut LADDER: String = String::from("Ladder");
        let mut enumeration: Option<Rc<RefCell<dyn Enumeration>>> = jcall!(tileTypeToTileIdsMap).keys();
        let mut idsWithTypeList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = None;
        let mut key: String = String::new();
        let mut basicPlatormGeographicMapCellType: Option<Rc<RefCell<BasicPlatormGeographicMapCellType>>> = None;
        while jcall!(this.enumerationUtil).hasMoreElements(enumeration.clone()) {
            key = { let java_value = ({ let java_object = (jcall!(this.enumerationUtil).nextElement(enumeration.clone())).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() }).clone(); java_value };
            jcall!(this.logUtil).putF(key.clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).INIT.clone(); java_field }).clone());
            idsWithTypeList = { let java_value = ({ let erased = (jcall!(tileTypeToTileIdsMap).get(crate::java_into_object(key.clone()))).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) }).clone(); java_value };
            basicPlatormGeographicMapCellType = BasicPlatormGeographicMapCellType::new(idsWithTypeList.clone());
            if (key == PLATFORM.clone()) {
                BLOCK_CELL_TYPE = basicPlatormGeographicMapCellType.clone();
            }
            if (key == JUMP_TRHU.clone()) {
                JUMP_THRU_CELL_TYPE = basicPlatormGeographicMapCellType.clone();
            }
            if (key == LADDER.clone()) {
                LADDER_CELL_TYPE = basicPlatormGeographicMapCellType.clone();
            }
        }
        this.BLOCK_CELL_TYPE = BLOCK_CELL_TYPE.clone();
        this.JUMP_THRU_CELL_TYPE = JUMP_THRU_CELL_TYPE.clone();
        this.LADDER_CELL_TYPE = LADDER_CELL_TYPE.clone();
        GeographicMapCellType::new(this.maxTileId - 1, 0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>);
        GeographicMapCellType::new(this.maxTileId - 2, 0).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>);
    }

    pub fn new(mut tileTypeToTileIdsMap: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>, mut maxTileId: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(tileTypeToTileIdsMap, maxTileId);
        this
    }
    

    pub fn getStartType(&mut self) -> i32 {
        return self.maxTileId - 1;
    }
    

    pub fn getEndType(&mut self) -> i32 {
        return self.maxTileId - 2;
    }
    

    pub fn getEmptyType(&mut self) -> i32 {
        return 0;
    }
    

    pub fn isPath(&mut self, mut cellType: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>>) -> bool {
        if { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn::getType(jcall!(cellType)) } == 0 {
            return true;
        }
        return false;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicPlatormGeographicMapCellTypeFactory GeographicMapCellTypeFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BasicPlatormGeographicMapCellTypeFactory GeographicMapCellTypeFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: GeographicMapCellTypeFactory::default_struct(),
            enumerationUtil: None,
            BLOCK_CELL_TYPE: None,
            JUMP_THRU_CELL_TYPE: None,
            LADDER_CELL_TYPE: None,
            maxTileId: 0,
        }
    }
}
impl std::ops::Deref for BasicPlatormGeographicMapCellTypeFactory {
    type Target = GeographicMapCellTypeFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BasicPlatormGeographicMapCellTypeFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn for BasicPlatormGeographicMapCellTypeFactory {
    fn as_GeographicMapCellTypeFactory(&self) -> &crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory { &self.base }
    fn as_GeographicMapCellTypeFactory_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory { &mut self.base }
    fn getStartType(&mut self) -> i32 { Self::getStartType(self) }
    fn getEndType(&mut self) -> i32 { Self::getEndType(self) }
    fn getEmptyType(&mut self) -> i32 { Self::getEmptyType(self) }
    fn isPath(&mut self, mut cellType: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>>) -> bool { Self::isPath(self, cellType) }
}



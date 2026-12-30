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
// package org.allbinary.game.ai.path
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::direction::Direction::Direction;
use crate::org::allbinary::direction::DirectionFactory::DirectionFactory;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::math::AngleInfo::AngleInfo;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistory::GeographicMapCellHistory;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapDirectionUtil::GeographicMapDirectionUtil;
use crate::org::allbinary::media::graphics::geography::pathfinding::GeographicMapCellPathHistoryInfo::GeographicMapCellPathHistoryInfo;
use crate::java::lang::Exception::*;
use super::BasicDirectionAIHelper::BasicDirectionAIHelper;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BasicAIProcessor {
    pub name: String,
    pub geographicMapCellHistory: Option<Rc<RefCell<GeographicMapCellHistory>>>,
    pub geographicMapCellPositionBasicArrayList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub geographicMapCellPathHistoryInfo: Option<Rc<RefCell<GeographicMapCellPathHistoryInfo>>>,
    pub basicAI: Option<Rc<RefCell<BasicDirectionAIHelper>>>,
    pub geographicMapDirectionUtil: Option<Rc<RefCell<GeographicMapDirectionUtil>>>,
}


impl BasicAIProcessor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut name: String, mut geographicMapCellHistory: Option<Rc<RefCell<GeographicMapCellHistory>>>, mut geographicMapCellPathHistoryInfo: Option<Rc<RefCell<GeographicMapCellPathHistoryInfo>>>, mut chosenPathList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut angleInfo: Option<Rc<RefCell<AngleInfo>>>, mut seed: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(name, geographicMapCellHistory, geographicMapCellPathHistoryInfo, chosenPathList, angleInfo, seed);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut name: String, mut geographicMapCellHistory: Option<Rc<RefCell<GeographicMapCellHistory>>>, mut geographicMapCellPathHistoryInfo: Option<Rc<RefCell<GeographicMapCellPathHistoryInfo>>>, mut chosenPathList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut angleInfo: Option<Rc<RefCell<AngleInfo>>>, mut seed: i32) {
        let this: &mut Self = self;
        this.geographicMapDirectionUtil = GeographicMapDirectionUtil::getInstance();
        this.name = name.clone();
        this.geographicMapCellHistory = geographicMapCellHistory.clone();
        this.geographicMapCellPositionBasicArrayList = chosenPathList.clone();
        this.geographicMapCellPathHistoryInfo = geographicMapCellPathHistoryInfo.clone();
        { let java_arguments = (name.clone(),); this.setName(java_arguments.0) };
        { let java_arguments = (geographicMapCellHistory.clone(), chosenPathList.clone(),); this.setNewPath(java_arguments.0, java_arguments.1) };
        this.basicAI = BasicDirectionAIHelper::new({ let java_argument = this.getName(); java_argument }, angleInfo.clone());
    }

    pub fn new(mut name: String, mut geographicMapCellHistory: Option<Rc<RefCell<GeographicMapCellHistory>>>, mut geographicMapCellPathHistoryInfo: Option<Rc<RefCell<GeographicMapCellPathHistoryInfo>>>, mut chosenPathList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut angleInfo: Option<Rc<RefCell<AngleInfo>>>, mut seed: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(name, geographicMapCellHistory, geographicMapCellPathHistoryInfo, chosenPathList, angleInfo, seed);
        this
    }
    

    pub fn setNewPath(&mut self, mut geographicMapCellHistory: Option<Rc<RefCell<GeographicMapCellHistory>>>, mut chosenPathList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        self.setGeographicMapCellHistory(geographicMapCellHistory.clone());
        self.geographicMapCellPositionBasicArrayList = chosenPathList.clone();
        self.init();
    }
    

    pub fn init(&mut self) {
        self.geographicMapCellPathHistoryInfo = GeographicMapCellPathHistoryInfo::new();
        { let java_receiver = self.geographicMapCellPathHistoryInfo.clone(); let java_arguments = ({ let erased = ({ let java_arguments = ({ let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.geographicMapCellPositionBasicArrayList)) } - 1,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.geographicMapCellPositionBasicArrayList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>) }) },); jcall!(java_receiver).setPreviousOnPathGeographicMapCellPosition(java_arguments.0); };
        { let java_receiver = self.geographicMapCellPathHistoryInfo.clone(); let java_arguments = ({ let erased = ({ let java_arguments = ({ let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.geographicMapCellPositionBasicArrayList)) } - 1,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.geographicMapCellPositionBasicArrayList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>) }) },); jcall!(java_receiver).setNextOnPathGeographicMapCellPosition(java_arguments.0); };
        self.update();
    }
    

    // throws Exception
    pub fn goTowardNextChosenOnPathPosition(&mut self, mut currentGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> i32 {
        let mut keyDirection: i32 = -1;
        let mut goToGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = jcall!(self.geographicMapCellPathHistoryInfo).getNextChosenOnPathGeographicMapCellPosition();
        let mut geographicMapDirectionData: Option<Rc<RefCell<Direction>>> = jcall!(self.geographicMapDirectionUtil).getDirectionFromCellPositionToAdjacentCellPosition(currentGeographicMapCellPosition.clone(), goToGeographicMapCellPosition.clone());
        if match (&geographicMapDirectionData, &({ let java_field = jcall!(DirectionFactory::getInstance()).NOT_BORDERED_WITH.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            geographicMapDirectionData = { let java_value = (jcall!(self.geographicMapDirectionUtil).getDirectionFromCellPositionToCellPosition(currentGeographicMapCellPosition.clone(), goToGeographicMapCellPosition.clone())).clone(); java_value };
        }
        keyDirection = { let java_value = (jcall!(self.basicAI).getAIKeyPressedFromDirection(geographicMapDirectionData.clone())).clone(); java_value };
        return keyDirection.clone();
    }
    

    pub fn update(&mut self) {
        { let java_receiver = self.geographicMapCellPathHistoryInfo.clone(); let java_arguments = ({ let java_argument = jcall!(self.getGeographicMapCellHistory()).getFirstUnvisited(); java_argument },); jcall!(java_receiver).setNextUnvisitedOnPathGeographicMapCellPosition(java_arguments.0); };
        { let java_receiver = self.geographicMapCellPathHistoryInfo.clone(); let java_arguments = ({ let java_argument = jcall!(self.geographicMapCellPathHistoryInfo).getNextUnvisitedOnPathGeographicMapCellPosition(); java_argument },); jcall!(java_receiver).setNextChosenOnPathGeographicMapCellPosition(java_arguments.0); };
    }
    

    // throws Exception
    pub fn processAI(&mut self, mut myManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut currentGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> i32 {
        let mut keyDirection: i32 = -1;
        if jcall!(self.geographicMapCellPositionBasicArrayList).contains(crate::java::lang::JavaSelf::java_box_reference(currentGeographicMapCellPosition.clone())) {
            self.update();
            keyDirection = self.goTowardNextChosenOnPathPosition(currentGeographicMapCellPosition.clone());
            jcall!(self.geographicMapCellPathHistoryInfo).setPreviousOnPathGeographicMapCellPosition(currentGeographicMapCellPosition.clone());
        } else {
            keyDirection = self.goTowardNextChosenOnPathPosition(currentGeographicMapCellPosition.clone());
        }
        return keyDirection.clone();
    }
    

    pub fn getName(&mut self) -> String {
        return self.name.clone();
    }
    

    pub fn setName(&mut self, mut name: String) {
        self.name = name.clone();
    }
    

    pub fn getGeographicMapCellPathHistoryInfo(&mut self) -> Option<Rc<RefCell<GeographicMapCellPathHistoryInfo>>> {
        return self.geographicMapCellPathHistoryInfo.clone();
    }
    

    pub fn setGeographicMapCellPathHistoryInfo(&mut self, mut geographicMapCellPathHistoryInfo: Option<Rc<RefCell<GeographicMapCellPathHistoryInfo>>>) {
        self.geographicMapCellPathHistoryInfo = geographicMapCellPathHistoryInfo.clone();
    }
    

    pub fn getGeographicMapCellHistory(&mut self) -> Option<Rc<RefCell<GeographicMapCellHistory>>> {
        return self.geographicMapCellHistory.clone();
    }
    

    pub fn setGeographicMapCellHistory(&mut self, mut geographicMapCellHistory: Option<Rc<RefCell<GeographicMapCellHistory>>>) {
        self.geographicMapCellHistory = geographicMapCellHistory.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BasicAIProcessor ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            name: String::new(),
            geographicMapCellHistory: None,
            geographicMapCellPositionBasicArrayList: None,
            geographicMapCellPathHistoryInfo: None,
            basicAI: None,
            geographicMapDirectionUtil: None,
        }
    }
}


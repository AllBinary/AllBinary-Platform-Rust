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
// package org.allbinary.media.graphics.geography.map.racetrack.drop
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellHistory::GeographicMapCellHistory;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory;
use crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGenerator;
use crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::racetrack::NullRaceTrackGeographicMap::NullRaceTrackGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellType::RaceTrackGeographicMapCellType;
use crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactory;
use crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapInterface::RaceTrackGeographicMapInterface;
use crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackRoadsGeographicMapCellHistoryFactory::RaceTrackRoadsGeographicMapCellHistoryFactory;
use crate::org::allbinary::time::GameTickTimeDelayHelperFactory::GameTickTimeDelayHelperFactory;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RaceTrackDropCellPositionGenerator {
    pub base: BaseDropCellPositionGenerator,
    pub list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub timeDelayHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub STRAIGHTAWAY: i32,
    pub raceTrackGeographicMap: Option<Rc<RefCell<dyn RaceTrackGeographicMapInterface>>>,
    pub raceTrackGeographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>>,
    pub basicArrayListUtil: Option<Rc<RefCell<BasicArrayListUtil>>>,
}


impl RaceTrackDropCellPositionGenerator {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: BaseDropCellPositionGenerator::new_struct(),
            list: None,
            timeDelayHelper: None,
            STRAIGHTAWAY: 0,
            raceTrackGeographicMap: None,
            raceTrackGeographicMapCellTypeFactory: None,
            basicArrayListUtil: None,
        };
        this.list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        this.STRAIGHTAWAY = 4;
        this.raceTrackGeographicMap = crate::org::allbinary::media::graphics::geography::map::racetrack::NullRaceTrackGeographicMap::NullRaceTrackGeographicMap_NULL_RACE_TRACK_GEOGRAPHIC_MAP.with(Clone::clone).clone().map(|reference| reference as Rc<RefCell<dyn RaceTrackGeographicMapInterface>>);
        this.raceTrackGeographicMapCellTypeFactory = GeographicMapCellTypeFactory::getInstance();
        this.basicArrayListUtil = BasicArrayListUtil::getInstance();
        this.timeDelayHelper = TimeDelayHelper::new(10000).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn init(&mut self) {
        { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(self.list)) };
    }
    

    // throws Exception
    pub fn isDropAllowedAt(&mut self, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> bool {
        let mut raceTrackGeographicMapCellType: Option<Rc<RefCell<RaceTrackGeographicMapCellType>>> = (jcall!(self.raceTrackGeographicMap).getCellTypeAt(geographicMapCellPosition.clone())).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<RaceTrackGeographicMapCellType>() }, "ClassCastException: not a RaceTrackGeographicMapCellType"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<RaceTrackGeographicMapCellType>) } });
        let mut raceTrackGeographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactoryDyn>>> = (self.raceTrackGeographicMapCellTypeFactory).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapCellTypeFactory::RaceTrackGeographicMapCellTypeFactoryDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        if match (&raceTrackGeographicMapCellType, &({ let java_field = jcall!(raceTrackGeographicMapCellTypeFactory).as_RaceTrackGeographicMapCellTypeFactory_mut().HORIZONTAL_STRAIGHT_ROAD_CELL_TYPE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || match (&raceTrackGeographicMapCellType, &({ let java_field = jcall!(raceTrackGeographicMapCellTypeFactory).as_RaceTrackGeographicMapCellTypeFactory_mut().VERTICAL_STRAIGHT_ROAD_CELL_TYPE.clone(); java_field })) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            return true;
        }
        return false;
    }
    

    // throws Exception
    pub fn update(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>) {
        { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn::init(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut baseRaceTrackGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>>> = (geographicMapInterface).clone().map(|reference| crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>(reference.as_ref().as_ptr() as *mut () as usize).expect("ClassCastException: incompatible Java class"));
        self.raceTrackGeographicMap = baseRaceTrackGeographicMap.clone().map(|_java_reference| -> Rc<RefCell<dyn RaceTrackGeographicMapInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") });
        self.raceTrackGeographicMapCellTypeFactory = { let java_value = (jcall!(baseRaceTrackGeographicMap).getGeographicMapCellTypeFactory()).clone(); java_value }.map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>);
        let mut roadGeographicMapCellHistory: Option<Rc<RefCell<GeographicMapCellHistory>>> = RaceTrackRoadsGeographicMapCellHistoryFactory::getInstance();
        let mut trackedList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(roadGeographicMapCellHistory).getTracked();
        let mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> = None;
        let mut lastIndex: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(trackedList)) } - 1;
        let mut total: i32 = 0;
        let mut ahead: i32 = 0;
        for index in ((0) + 1..=lastIndex).rev() {
            geographicMapCellPosition = { let java_value = ({ let erased = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(trackedList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>) }) }).clone(); java_value };
            total = 0;
            ahead = index.clone();
            while { let java_arguments = ({ let erased = ({ let java_arguments = (ahead.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(trackedList), java_arguments.0) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>) }) },); <dyn crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn>::isDropAllowedAt(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) } {
                total += 1;
                if total > self.STRAIGHTAWAY {
                    { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(geographicMapCellPosition.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(self.list), java_arguments.0) };
                    break;
                }
                ahead += 1;
                if ahead > lastIndex {
                    break;
                }
            }
        }
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.list)) };
        for index in (0..=size - 1).rev() {
            { let java_arguments = (allBinaryGameLayerManager.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>), index.clone(),); crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn::drop(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
        }
    }
    

    // throws Exception
    pub fn processTick(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        if { let java_receiver = self.timeDelayHelper.clone(); let java_arguments = (({ let java_field = jcall!(GameTickTimeDelayHelperFactory::getInstance()).startTime.clone(); java_field }).clone(),); let java_result = jcall!(java_receiver).isTime(java_arguments.0); java_result } {
            let mut index: i32 = jcall!(self.basicArrayListUtil).getRandomIndex(self.list.clone());
            { let java_arguments = (allBinaryLayerManager.clone(), index.clone(),); crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn::drop(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0, java_arguments.1) };
        }
    }
    

    // throws Exception
    pub fn drop(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut index: i32) {
        panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = ({ let java_field = jcall!(CommonStrings::getInstance()).NOT_IMPLEMENTED.clone(); java_field }).clone(); java_argument })));
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::drop::DropCellPositionGeneratorInterface::DropCellPositionGeneratorInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::drop::DropCellPositionGeneratorInterface::DropCellPositionGeneratorInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackDropCellPositionGenerator BaseDropCellPositionGenerator ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::drop::RaceTrackDropCellPositionGenerator::RaceTrackDropCellPositionGeneratorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGeneratorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGeneratorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackDropCellPositionGenerator BaseDropCellPositionGenerator ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGeneratorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGeneratorDyn>>));
        }
        this
    }
}
impl std::ops::Deref for RaceTrackDropCellPositionGenerator {
    type Target = BaseDropCellPositionGenerator;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RaceTrackDropCellPositionGenerator {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait RaceTrackDropCellPositionGeneratorDyn: crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGeneratorDyn {
    fn as_RaceTrackDropCellPositionGenerator(&self) -> &RaceTrackDropCellPositionGenerator;
    fn as_RaceTrackDropCellPositionGenerator_mut(&mut self) -> &mut RaceTrackDropCellPositionGenerator;
    fn init(&mut self) { RaceTrackDropCellPositionGenerator::init(self.as_RaceTrackDropCellPositionGenerator_mut()) }
    fn drop(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut index: i32) { RaceTrackDropCellPositionGenerator::drop(self.as_RaceTrackDropCellPositionGenerator_mut(), allBinaryLayerManager, index) }
}
impl RaceTrackDropCellPositionGeneratorDyn for RaceTrackDropCellPositionGenerator {
    fn as_RaceTrackDropCellPositionGenerator(&self) -> &RaceTrackDropCellPositionGenerator { self }
    fn as_RaceTrackDropCellPositionGenerator_mut(&mut self) -> &mut RaceTrackDropCellPositionGenerator { self }
}

impl crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGeneratorDyn for RaceTrackDropCellPositionGenerator {
    fn as_BaseDropCellPositionGenerator(&self) -> &crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGenerator { &self.base }
    fn as_BaseDropCellPositionGenerator_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGenerator { &mut self.base }
}
impl crate::org::allbinary::media::graphics::geography::map::drop::DropCellPositionGeneratorInterface::DropCellPositionGeneratorInterface for RaceTrackDropCellPositionGenerator {
    fn getName(&mut self) -> String { crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGenerator::getName(crate::org::allbinary::media::graphics::geography::map::drop::BaseDropCellPositionGenerator::BaseDropCellPositionGeneratorDyn::as_BaseDropCellPositionGenerator_mut(self)) }
    fn update(&mut self, mut allBinaryGameLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManagerDyn>>>, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>) { Self::update(self, allBinaryGameLayerManager, geographicMapInterface) }
    fn processTick(&mut self, mut allBinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processTick(self, allBinaryLayerManager) }
    fn isDropAllowedAt(&mut self, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> bool { Self::isDropAllowedAt(self, geographicMapCellPosition) }
}



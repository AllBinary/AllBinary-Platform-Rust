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
// package org.allbinary.media.graphics.geography.map.racetrack
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactory;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionFactoryInterface::GeographicMapCellPositionFactoryInterface;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellType;
use crate::java::lang::Exception::*;
use super::RaceTrackGeographicMapInterface::RaceTrackGeographicMapInterface;
use super::RaceTrackInfo::RaceTrackInfo;
use super::RaceTrackData::RaceTrackData;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct BaseRaceTrackGeographicMap {
    pub base: BasicGeographicMap,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub raceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>,
    pub raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>,
    pub miniGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>,
}

impl RaceTrackGeographicMapInterface for BaseRaceTrackGeographicMap {
    fn getRaceTrackInfo(&mut self) -> Option<Rc<RefCell<RaceTrackInfo>>> { Self::getRaceTrackInfo(self) }
    fn setRaceTrackInfo(&mut self, mut aRaceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>) { Self::setRaceTrackInfo(self, aRaceTrackInfo) }
    fn getRaceTrackData(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>> { Self::getRaceTrackData(self) }
    fn setRaceTrackData(&mut self, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>) { Self::setRaceTrackData(self, raceTrackData) }
}
impl crate::org::allbinary::media::graphics::geography::map::GeographicMapInterface::GeographicMapInterface for BaseRaceTrackGeographicMap {
    fn getId(&mut self) -> Option<i32> { Self::getId(self) }
    fn getName(&mut self) -> String { Self::getName(self) }
    fn reset(&mut self) { Self::reset(self) }
    fn getAllBinaryTiledLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> { Self::getAllBinaryTiledLayer(self) }
    fn getCellPositionsAt(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>>, p2: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>>, p3: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>>) -> bool { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellPositionsAt(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2, p3) }
    fn getCellPositionAtXY(&mut self, p1: i32, p2: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellPositionAtXY(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2) }
    fn getCellPositionAtXYNoThrow(&mut self, p1: i32, p2: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellPositionAtXYNoThrow(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2) }
    fn getCellTypeFromMapCellTypeInt(&mut self, mut cellTypeId: i32) -> i32 { Self::getCellTypeFromMapCellTypeInt(self, cellTypeId) }
    fn getCellTypeAtXY(&mut self, p1: i32, p2: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellTypeAtXY(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2) }
    fn getCellTypeAt(&mut self, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> { Self::getCellTypeAt(self, cellPosition) }
    fn getGeographicMapCellPositionFactory(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMapCellPositionFactory::BasicGeographicMapCellPositionFactoryDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getGeographicMapCellPositionFactory(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self)) }
    fn getGeographicMapCellPositionFactoryInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionFactoryInterface::GeographicMapCellPositionFactoryInterface>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getGeographicMapCellPositionFactoryInterface(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self)) }
    fn getForegroundBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getForegroundBasicColor(self) }
    fn getBackgroundBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getBackgroundBasicColor(self) }
}

impl BaseRaceTrackGeographicMap {
    

    pub fn new_struct(mut raceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>, mut tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>, mut miniGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut geographicMapCellPositionFactoryInterface: Option<Rc<RefCell<dyn GeographicMapCellPositionFactoryInterface>>>, mut geographicMapCellPositionBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactoryDyn>>>, mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(raceTrackInfo, raceTrackData, tiledLayer, miniGeographicMap, geographicMapCellPositionFactoryInterface, geographicMapCellPositionBaseFactory, geographicMapCellTypeFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut raceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>, mut tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>, mut miniGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut geographicMapCellPositionFactoryInterface: Option<Rc<RefCell<dyn GeographicMapCellPositionFactoryInterface>>>, mut geographicMapCellPositionBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactoryDyn>>>, mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct({ let java_argument = jcall!(raceTrackInfo).getId(); java_argument }, { let java_argument = jcall!(raceTrackInfo).getName(); java_argument }, { let java_argument = jcall!(raceTrackData).getCellTypeIdToGeographicMapCellTypeArray(); java_argument }, tiledLayer.clone(), { let java_argument = jcall!(raceTrackInfo).getForegroundBasicColor(); java_argument }, { let java_argument = jcall!(raceTrackInfo).getBackgroundBasicColor(); java_argument }, geographicMapCellPositionFactoryInterface.clone(), geographicMapCellPositionBaseFactory.clone(), geographicMapCellTypeFactory.clone());
        this.logUtil = LogUtil::getInstance();
        // super(...) is in the struct literal above
        this.raceTrackInfo = raceTrackInfo.clone();
        this.raceTrackData = raceTrackData.clone();
        this.miniGeographicMap = miniGeographicMap.clone();
        let mut miniTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(this.miniGeographicMap)) };
        if ({ let java_value = jcall!(miniTiledLayer).getColumns(); java_value }) != ({ let java_value = jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getGeographicMapCellPositionFactory(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }).getColumns(); java_value }) {
            let mut error: String = jcall!(StringMaker::new()).append(String::from("RaceTrackMap has incorrect Mini Map columns: ")).appendint({ let java_argument = jcall!(miniTiledLayer).getColumns(); java_argument }).append(String::from(" != ")).appendint({ let java_argument = jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getGeographicMapCellPositionFactory(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }).getColumns(); java_argument }).toString();
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(this.logUtil).putF(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            panic!("{:?}", format!("{}: {:?}", "Exception", (error.clone())));
        }
        if ({ let java_value = jcall!(miniTiledLayer).getRows(); java_value }) != ({ let java_value = jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::getGeographicMapCellPositionFactory(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&*this), this)) }).getRows(); java_value }) {
            let mut error: String = String::from("RaceTrackMap has incorrect Mini Map rows");
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(this.logUtil).putF(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            panic!("{:?}", format!("{}: {:?}", "Exception", (error.clone())));
        }
    }

    pub fn new(mut raceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>, mut tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>, mut miniGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut geographicMapCellPositionFactoryInterface: Option<Rc<RefCell<dyn GeographicMapCellPositionFactoryInterface>>>, mut geographicMapCellPositionBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactoryDyn>>>, mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(raceTrackInfo, raceTrackData, tiledLayer, miniGeographicMap, geographicMapCellPositionFactoryInterface, geographicMapCellPositionBaseFactory, geographicMapCellTypeFactory);
        this
    }
    

    pub fn getRaceTrackInfo(&mut self) -> Option<Rc<RefCell<RaceTrackInfo>>> {
        return self.raceTrackInfo.clone();
    }
    

    pub fn setRaceTrackInfo(&mut self, mut aRaceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>) {
        self.raceTrackInfo = aRaceTrackInfo.clone();
    }
    

    pub fn setMiniBasicGeographicMap(&mut self, mut miniBasicGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>) {
        self.miniGeographicMap = miniBasicGeographicMap.clone();
    }
    

    pub fn getMiniBasicGeographicMap(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> {
        return self.miniGeographicMap.clone();
    }
    

    pub fn getRaceTrackData(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>> {
        return self.raceTrackData.clone();
    }
    

    pub fn setRaceTrackData(&mut self, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>) {
        self.raceTrackData = raceTrackData.clone();
    }
    

    pub fn getId(&mut self) -> Option<i32> {
        return self.base.getId();
    }
    

    pub fn getName(&mut self) -> String {
        return self.base.getName();
    }
    

    pub fn reset(&mut self) {
        self.base.reset();
    }
    

    pub fn getAllBinaryTiledLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> {
        return self.base.getAllBinaryTiledLayer();
    }
    

    pub fn getCellTypeFromMapCellTypeInt(&mut self, mut cellTypeId: i32) -> i32 {
        return { let java_arguments = (cellTypeId.clone(),); self.base.getCellTypeFromMapCellTypeInt(java_arguments.0) };
    }
    

    // throws Exception
    pub fn getCellTypeAt(&mut self, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> {
        return { let java_arguments = (cellPosition.clone(),); self.base.getCellTypeAt(java_arguments.0) };
    }
    

    pub fn getForegroundBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        return self.base.getForegroundBasicColor();
    }
    

    pub fn getBackgroundBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> {
        return self.base.getBackgroundBasicColor();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn RaceTrackGeographicMapInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn RaceTrackGeographicMapInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapInterface::GeographicMapInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapInterface::GeographicMapInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapInterface::RaceTrackGeographicMapInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " BaseRaceTrackGeographicMap BasicGeographicMap SimpleGeographicMap ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " BaseRaceTrackGeographicMap BasicGeographicMap SimpleGeographicMap ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " BaseRaceTrackGeographicMap BasicGeographicMap SimpleGeographicMap ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BasicGeographicMap::default_struct(),
            logUtil: None,
            raceTrackInfo: None,
            raceTrackData: None,
            miniGeographicMap: None,
        }
    }
}
impl std::ops::Deref for BaseRaceTrackGeographicMap {
    type Target = BasicGeographicMap;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for BaseRaceTrackGeographicMap {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait BaseRaceTrackGeographicMapDyn: crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn {
    fn as_BaseRaceTrackGeographicMap(&self) -> &BaseRaceTrackGeographicMap;
    fn as_BaseRaceTrackGeographicMap_mut(&mut self) -> &mut BaseRaceTrackGeographicMap;
    fn getRaceTrackInfo(&mut self) -> Option<Rc<RefCell<RaceTrackInfo>>> { BaseRaceTrackGeographicMap::getRaceTrackInfo(self.as_BaseRaceTrackGeographicMap_mut()) }
    fn setRaceTrackInfo(&mut self, mut aRaceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>) { BaseRaceTrackGeographicMap::setRaceTrackInfo(self.as_BaseRaceTrackGeographicMap_mut(), aRaceTrackInfo) }
    fn setMiniBasicGeographicMap(&mut self, mut miniBasicGeographicMap: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>) { BaseRaceTrackGeographicMap::setMiniBasicGeographicMap(self.as_BaseRaceTrackGeographicMap_mut(), miniBasicGeographicMap) }
    fn getMiniBasicGeographicMap(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>> { BaseRaceTrackGeographicMap::getMiniBasicGeographicMap(self.as_BaseRaceTrackGeographicMap_mut()) }
    fn getRaceTrackData(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>> { BaseRaceTrackGeographicMap::getRaceTrackData(self.as_BaseRaceTrackGeographicMap_mut()) }
    fn setRaceTrackData(&mut self, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>) { BaseRaceTrackGeographicMap::setRaceTrackData(self.as_BaseRaceTrackGeographicMap_mut(), raceTrackData) }
}
impl BaseRaceTrackGeographicMapDyn for BaseRaceTrackGeographicMap {
    fn as_BaseRaceTrackGeographicMap(&self) -> &BaseRaceTrackGeographicMap { self }
    fn as_BaseRaceTrackGeographicMap_mut(&mut self) -> &mut BaseRaceTrackGeographicMap { self }
}

impl crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn for BaseRaceTrackGeographicMap {
    fn as_BasicGeographicMap(&self) -> &crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap { &self.base }
    fn as_BasicGeographicMap_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap { &mut self.base }
}
impl crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn for BaseRaceTrackGeographicMap {
    fn as_SimpleGeographicMap(&self) -> &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMap { &self.base.base }
    fn as_SimpleGeographicMap_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMap { &mut self.base.base }
    fn getId(&mut self) -> Option<i32> { Self::getId(self) }
    fn getName(&mut self) -> String { Self::getName(self) }
    fn reset(&mut self) { Self::reset(self) }
    fn getAllBinaryTiledLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> { Self::getAllBinaryTiledLayer(self) }
    fn getCellTypeAt(&mut self, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> { Self::getCellTypeAt(self, cellPosition) }
    fn getCellTypeFromMapCellTypeInt(&mut self, mut cellTypeId: i32) -> i32 { Self::getCellTypeFromMapCellTypeInt(self, cellTypeId) }
    fn getForegroundBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getForegroundBasicColor(self) }
    fn getBackgroundBasicColor(&mut self) -> Option<Rc<RefCell<BasicColor>>> { Self::getBackgroundBasicColor(self) }
}



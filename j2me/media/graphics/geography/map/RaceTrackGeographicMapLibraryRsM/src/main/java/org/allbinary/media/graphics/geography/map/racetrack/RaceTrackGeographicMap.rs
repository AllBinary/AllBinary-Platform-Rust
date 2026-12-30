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
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactory;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionFactoryInterface::GeographicMapCellPositionFactoryInterface;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory;
use crate::java::lang::Exception::*;
use super::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap;
use super::CustomMapGeneratorBase::CustomMapGeneratorBase;
use super::BasicGeographicMapFactory::BasicGeographicMapFactory;
use super::RaceTrackInfo::RaceTrackInfo;
use super::RaceTrackData::RaceTrackData;
use super::AllBinaryTiledLayerFactoryInterface::AllBinaryTiledLayerFactoryInterface;
use super::CustomMapGeneratorBaseFactory::CustomMapGeneratorBaseFactory;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RaceTrackGeographicMap {
    pub base: BaseRaceTrackGeographicMap,
    pub customMapGenerator: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::CustomMapGeneratorBase::CustomMapGeneratorBaseDyn>>>,
}

impl crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapInterface::RaceTrackGeographicMapInterface for RaceTrackGeographicMap {
    fn getRaceTrackInfo(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackInfo::RaceTrackInfo>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getRaceTrackInfo(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn setRaceTrackInfo(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackInfo::RaceTrackInfo>>>) { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::setRaceTrackInfo(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self), p1) }
    fn getRaceTrackData(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getRaceTrackData(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn setRaceTrackData(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>) { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::setRaceTrackData(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self), p1) }
}
impl crate::org::allbinary::media::graphics::geography::map::GeographicMapInterface::GeographicMapInterface for RaceTrackGeographicMap {
    fn getId(&mut self) -> Option<i32> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getId(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getName(&mut self) -> String { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getName(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn reset(&mut self) { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::reset(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getAllBinaryTiledLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getAllBinaryTiledLayer(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getCellPositionsAt(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::layer::Layer::LayerDyn>>>, p2: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>>, p3: Vec<Vec<Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>>>) -> bool { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellPositionsAt(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2, p3) }
    fn getCellPositionAtXY(&mut self, p1: i32, p2: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellPositionAtXY(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2) }
    fn getCellPositionAtXYNoThrow(&mut self, p1: i32, p2: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellPositionAtXYNoThrow(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2) }
    fn getCellTypeFromMapCellTypeInt(&mut self, p1: i32) -> i32 { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getCellTypeFromMapCellTypeInt(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self), p1) }
    fn getCellTypeAtXY(&mut self, p1: i32, p2: i32) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getCellTypeAtXY(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self), p1, p2) }
    fn getCellTypeAt(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getCellTypeAt(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self), p1) }
    fn getGeographicMapCellPositionFactory(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMapCellPositionFactory::BasicGeographicMapCellPositionFactoryDyn>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getGeographicMapCellPositionFactory(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self)) }
    fn getGeographicMapCellPositionFactoryInterface(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionFactoryInterface::GeographicMapCellPositionFactoryInterface>>> { crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap::getGeographicMapCellPositionFactoryInterface(crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn::as_BasicGeographicMap_mut(self)) }
    fn getForegroundBasicColor(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getForegroundBasicColor(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getBackgroundBasicColor(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getBackgroundBasicColor(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
}

impl RaceTrackGeographicMap {
    

    pub fn new_struct(mut raceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>, mut tiledLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryTiledLayerFactoryInterface>>>, mut geographicMapCellPositionFactoryInterface: Option<Rc<RefCell<dyn GeographicMapCellPositionFactoryInterface>>>, mut geographicMapCellPositionBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactoryDyn>>>, mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>>, mut customMapGeneratorBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::CustomMapGeneratorBaseFactory::CustomMapGeneratorBaseFactoryDyn>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(raceTrackInfo, raceTrackData, tiledLayerFactoryInterface, geographicMapCellPositionFactoryInterface, geographicMapCellPositionBaseFactory, geographicMapCellTypeFactory, customMapGeneratorBaseFactory);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut raceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>, mut tiledLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryTiledLayerFactoryInterface>>>, mut geographicMapCellPositionFactoryInterface: Option<Rc<RefCell<dyn GeographicMapCellPositionFactoryInterface>>>, mut geographicMapCellPositionBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactoryDyn>>>, mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>>, mut customMapGeneratorBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::CustomMapGeneratorBaseFactory::CustomMapGeneratorBaseFactoryDyn>>>) {
        let this: &mut Self = self;
    this.base.init_struct(raceTrackInfo.clone(), raceTrackData.clone(), { let java_argument = jcall!(tiledLayerFactoryInterface).getInstance(raceTrackInfo.clone(), raceTrackData.clone()); java_argument }, { let java_argument = jcall!(BasicGeographicMapFactory::new()).getInstance(raceTrackInfo.clone(), raceTrackData.clone(), tiledLayerFactoryInterface.clone(), geographicMapCellPositionFactoryInterface.clone(), geographicMapCellTypeFactory.clone()); java_argument }, geographicMapCellPositionFactoryInterface.clone(), geographicMapCellPositionBaseFactory.clone(), geographicMapCellTypeFactory.clone());
        // super(...) is in the struct literal above
        this.customMapGenerator = { let java_value = ({ let java_arguments = (crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMap::RaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&*this)),); crate::org::allbinary::media::graphics::geography::map::racetrack::CustomMapGeneratorBaseFactory::CustomMapGeneratorBaseFactoryDyn::create(jcall!(customMapGeneratorBaseFactory), java_arguments.0) }).clone(); java_value };
    }

    pub fn new(mut raceTrackInfo: Option<Rc<RefCell<RaceTrackInfo>>>, mut raceTrackData: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackData::RaceTrackDataDyn>>>, mut tiledLayerFactoryInterface: Option<Rc<RefCell<dyn AllBinaryTiledLayerFactoryInterface>>>, mut geographicMapCellPositionFactoryInterface: Option<Rc<RefCell<dyn GeographicMapCellPositionFactoryInterface>>>, mut geographicMapCellPositionBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionBaseFactory::GeographicMapCellPositionBaseFactoryDyn>>>, mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>>, mut customMapGeneratorBaseFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::CustomMapGeneratorBaseFactory::CustomMapGeneratorBaseFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(raceTrackInfo, raceTrackData, tiledLayerFactoryInterface, geographicMapCellPositionFactoryInterface, geographicMapCellPositionBaseFactory, geographicMapCellTypeFactory, customMapGeneratorBaseFactory);
        this
    }
    

    pub fn getCustomMapGenerator(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::CustomMapGeneratorBase::CustomMapGeneratorBaseDyn>>> {
        return self.customMapGenerator.clone();
    }
    

    // throws Exception
    pub fn isValid(&mut self, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> bool {
        let mut customMapArray: Vec<Vec<i32>> = jcall!(self.customMapGenerator).getCustomMapArray();
        if jcall!(geographicMapCellPosition).getColumn() >= (customMapArray[(0) as usize].len() as i32) {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(String::from("Column: "));
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(geographicMapCellPosition).getColumn(); java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
            jcall!(stringBuffer).append(String::from(" not in: "));
            jcall!(stringBuffer).appendint((customMapArray[(0) as usize].len() as i32).clone());
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).IS_VALID.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            if jcall!(geographicMapCellPosition).getColumn() == (customMapArray[(0) as usize].len() as i32) {
                return true;
            } else {
                return false;
            }
        } else if jcall!(geographicMapCellPosition).getRow() > (customMapArray.len() as i32) {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(String::from("Row: "));
            { let java_receiver = stringBuffer.clone(); let java_arguments = ({ let java_argument = jcall!(geographicMapCellPosition).getRow(); java_argument },); jcall!(java_receiver).appendint(java_arguments.0); };
            jcall!(stringBuffer).append(String::from(" not in: "));
            jcall!(stringBuffer).appendint((customMapArray.len() as i32).clone());
            { let java_receiver = self.logUtil.clone(); let java_arguments = (jcall!(stringBuffer).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.commonStrings).IS_VALID.clone(); java_field }).clone(),); jcall!(java_receiver).putF(java_arguments.0, java_arguments.1, java_arguments.2); };
            if jcall!(geographicMapCellPosition).getRow() == (customMapArray.len() as i32) {
                return true;
            } else {
                return false;
            }
        }
        return true;
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapInterface::RaceTrackGeographicMapInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMapInterface::RaceTrackGeographicMapInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapInterface::GeographicMapInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapInterface::GeographicMapInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackGeographicMap BaseRaceTrackGeographicMap BasicGeographicMap SimpleGeographicMap ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMap::RaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::RaceTrackGeographicMap::RaceTrackGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackGeographicMap BaseRaceTrackGeographicMap BasicGeographicMap SimpleGeographicMap ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackGeographicMap BaseRaceTrackGeographicMap BasicGeographicMap SimpleGeographicMap ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " RaceTrackGeographicMap BaseRaceTrackGeographicMap BasicGeographicMap SimpleGeographicMap ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: BaseRaceTrackGeographicMap::default_struct(),
            customMapGenerator: None,
        }
    }
}
impl std::ops::Deref for RaceTrackGeographicMap {
    type Target = BaseRaceTrackGeographicMap;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RaceTrackGeographicMap {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait RaceTrackGeographicMapDyn: crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn {
    fn as_RaceTrackGeographicMap(&self) -> &RaceTrackGeographicMap;
    fn as_RaceTrackGeographicMap_mut(&mut self) -> &mut RaceTrackGeographicMap;
    fn getCustomMapGenerator(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::racetrack::CustomMapGeneratorBase::CustomMapGeneratorBaseDyn>>> { RaceTrackGeographicMap::getCustomMapGenerator(self.as_RaceTrackGeographicMap_mut()) }
    fn isValid(&mut self, mut geographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> bool { RaceTrackGeographicMap::isValid(self.as_RaceTrackGeographicMap_mut(), geographicMapCellPosition) }
}
impl RaceTrackGeographicMapDyn for RaceTrackGeographicMap {
    fn as_RaceTrackGeographicMap(&self) -> &RaceTrackGeographicMap { self }
    fn as_RaceTrackGeographicMap_mut(&mut self) -> &mut RaceTrackGeographicMap { self }
}

impl crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn for RaceTrackGeographicMap {
    fn as_BaseRaceTrackGeographicMap(&self) -> &crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap { &self.base }
    fn as_BaseRaceTrackGeographicMap_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap { &mut self.base }
}
impl crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn for RaceTrackGeographicMap {
    fn as_BasicGeographicMap(&self) -> &crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap { &self.base.base }
    fn as_BasicGeographicMap_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap { &mut self.base.base }
}
impl crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn for RaceTrackGeographicMap {
    fn as_SimpleGeographicMap(&self) -> &crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMap { &self.base.base.base }
    fn as_SimpleGeographicMap_mut(&mut self) -> &mut crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMap { &mut self.base.base.base }
    fn getId(&mut self) -> Option<i32> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getId(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getName(&mut self) -> String { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getName(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn reset(&mut self) { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::reset(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getAllBinaryTiledLayer(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getAllBinaryTiledLayer(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getCellTypeAt(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellType::GeographicMapCellTypeDyn>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getCellTypeAt(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self), p1) }
    fn getCellTypeFromMapCellTypeInt(&mut self, p1: i32) -> i32 { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getCellTypeFromMapCellTypeInt(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self), p1) }
    fn getForegroundBasicColor(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getForegroundBasicColor(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
    fn getBackgroundBasicColor(&mut self) -> Option<Rc<RefCell<crate::org::allbinary::graphics::color::BasicColor::BasicColor>>> { crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMap::getBackgroundBasicColor(crate::org::allbinary::media::graphics::geography::map::racetrack::BaseRaceTrackGeographicMap::BaseRaceTrackGeographicMapDyn::as_BaseRaceTrackGeographicMap_mut(self)) }
}



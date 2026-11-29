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
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPosition;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactory;
use crate::org::allbinary::media::graphics::geography::pathfinding::PathFindingInfo::PathFindingInfo;
use crate::org::allbinary::media::graphics::geography::pathfinding::PathFindingNode::PathFindingNode;
use crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPositionFactoryInitVisitorInterface::GeographicMapCellPositionFactoryInitVisitorInterface;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::java::lang::Exception::*;
use crate::java::lang::RuntimeException::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct BasePathFindingInfoFactory {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
}


impl BasePathFindingInfoFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            logUtil: None,
        };
        this.logUtil = LogUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    // throws Exception
    pub fn init(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut mapArray: Vec<Vec<i32>>) {
        jcall!(jcall!(geographicMapInterface).getGeographicMapCellPositionFactory()).visit(RaceTrackGeographicMapCellPositionFactoryInitVisitor::new(self as *const Self as *mut Self, None, None /* Java this: a &mut self method has no Rc of itself */, geographicMapInterface.clone(), pathFindingInfo.clone(), mapArray.clone()).map(|reference| reference as Rc<RefCell<dyn GeographicMapCellPositionFactoryInitVisitorInterface>>));
    }
    

    // throws Exception
    pub fn addStartPathFindingNode(&mut self, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut startGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) {
        jcall!(pathFindingInfo).addStartPathFindingNode(PathFindingNode::new(crate::java_into_object(({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone()), startGeographicMapCellPosition.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::pathfinding::PathFindingNode::PathFindingNodeDyn>>));
    }
    

    // throws Exception
    pub fn addEndPathFindingNode(&mut self, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut endGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) {
        jcall!(pathFindingInfo).addEndPathFindingNode(PathFindingNode::new(crate::java_into_object(({ let java_field = jcall!(NullUtil::getInstance()).NULL_OBJECT.clone(); java_field }).clone()), endGeographicMapCellPosition.clone()).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::pathfinding::PathFindingNode::PathFindingNodeDyn>>));
    }
    

    // throws Exception
    pub fn getInstancePathFindingInfo(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut graphArray: Vec<Vec<i32>>) -> Option<Rc<RefCell<PathFindingInfo>>> {
        panic!("{:?}", format!("{}: {:?}", "RuntimeException", ()));
    }
}
pub trait BasePathFindingInfoFactoryDyn: std::any::Any {
    fn as_BasePathFindingInfoFactory(&self) -> &BasePathFindingInfoFactory;
    fn as_BasePathFindingInfoFactory_mut(&mut self) -> &mut BasePathFindingInfoFactory;
    fn init(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut mapArray: Vec<Vec<i32>>) { BasePathFindingInfoFactory::init(self.as_BasePathFindingInfoFactory_mut(), geographicMapInterface, pathFindingInfo, mapArray) }
    fn addStartPathFindingNode(&mut self, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut startGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) { BasePathFindingInfoFactory::addStartPathFindingNode(self.as_BasePathFindingInfoFactory_mut(), pathFindingInfo, startGeographicMapCellPosition) }
    fn addEndPathFindingNode(&mut self, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut endGeographicMapCellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) { BasePathFindingInfoFactory::addEndPathFindingNode(self.as_BasePathFindingInfoFactory_mut(), pathFindingInfo, endGeographicMapCellPosition) }
    fn getInstancePathFindingInfo(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut graphArray: Vec<Vec<i32>>) -> Option<Rc<RefCell<PathFindingInfo>>> { BasePathFindingInfoFactory::getInstancePathFindingInfo(self.as_BasePathFindingInfoFactory_mut(), geographicMapInterface, graphArray) }
}
impl BasePathFindingInfoFactoryDyn for BasePathFindingInfoFactory {
    fn as_BasePathFindingInfoFactory(&self) -> &BasePathFindingInfoFactory { self }
    fn as_BasePathFindingInfoFactory_mut(&mut self) -> &mut BasePathFindingInfoFactory { self }
}


pub struct RaceTrackGeographicMapCellPositionFactoryInitVisitor {
    pub startLineId: i32,
    pub finishLineId: i32,
    pub pathFindingInfoFactory: Option<Rc<RefCell<dyn BasePathFindingInfoFactoryDyn>>>,
    pub geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>,
    pub pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>,
    pub mapArray: Vec<Vec<i32>>,
    pub jouter: *mut BasePathFindingInfoFactory,
    pub jouter_rc: Option<Rc<RefCell<dyn BasePathFindingInfoFactoryDyn>>>,
}

impl GeographicMapCellPositionFactoryInitVisitorInterface for RaceTrackGeographicMapCellPositionFactoryInitVisitor {
    fn visit(&mut self, mut tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) { Self::visit(self, tiledLayer, cellPosition) }
}

impl RaceTrackGeographicMapCellPositionFactoryInitVisitor {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
        

        pub fn new_struct(jouter: *mut BasePathFindingInfoFactory, jouter_rc: Option<Rc<RefCell<dyn BasePathFindingInfoFactoryDyn>>>, mut pathFindingInfoFactory: Option<Rc<RefCell<dyn BasePathFindingInfoFactoryDyn>>>, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut mapArray: Vec<Vec<i32>>) -> Self {
            let mut this = Self {
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            startLineId: 0,
            finishLineId: 0,
            pathFindingInfoFactory: None,
            geographicMapInterface: None,
            pathFindingInfo: None,
            mapArray: Vec::new(),
            };
            this.pathFindingInfoFactory = pathFindingInfoFactory.clone();
            this.geographicMapInterface = geographicMapInterface.clone();
            this.pathFindingInfo = pathFindingInfo.clone();
            this.mapArray = mapArray.clone();
            let mut raceTrackGeographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>> = jcall!(geographicMapInterface).getGeographicMapCellTypeFactory();
            this.startLineId = { let java_value = (jcall!(raceTrackGeographicMapCellTypeFactory).getStartType()).clone(); java_value };
            this.finishLineId = { let java_value = (jcall!(raceTrackGeographicMapCellTypeFactory).getEndType()).clone(); java_value };
            this
        }

        pub fn new(jouter: *mut BasePathFindingInfoFactory, jouter_rc: Option<Rc<RefCell<dyn BasePathFindingInfoFactoryDyn>>>, mut pathFindingInfoFactory: Option<Rc<RefCell<dyn BasePathFindingInfoFactoryDyn>>>, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut pathFindingInfo: Option<Rc<RefCell<PathFindingInfo>>>, mut mapArray: Vec<Vec<i32>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), pathFindingInfoFactory, geographicMapInterface, pathFindingInfo, mapArray))))
        }
        

        // throws Exception
        pub fn visit(&mut self, mut tiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>>, mut cellPosition: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellPosition::GeographicMapCellPositionDyn>>>) {
            let mut row: i32 = jcall!(cellPosition).getRow();
            let mut column: i32 = jcall!(cellPosition).getColumn();
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut cellTypeId: i32 = self.mapArray[(row) as usize][(column) as usize].clone();
                let mut geographicCellType: i32 = jcall!(self.geographicMapInterface).getCellTypeFromMapCellTypeInt(cellTypeId.clone());
                if geographicCellType == self.startLineId {
                    jcall!(self.pathFindingInfoFactory).addStartPathFindingNode(self.pathFindingInfo.clone(), cellPosition.clone());
                }
                if geographicCellType == self.finishLineId {
                    if geographicCellType == self.startLineId {
                        { let java_receiver = self.pathFindingInfoFactory.clone(); let java_arguments = (self.pathFindingInfo.clone(), jcall!(jcall!(self.geographicMapInterface).getGeographicMapCellPositionFactoryInterface()).getInstance(self.geographicMapInterface.clone(), jcall!(cellPosition).getColumn(), jcall!(cellPosition).getRow(), jcall!(tiledLayer).getColumns(), jcall!(tiledLayer).getRows(), jcall!(tiledLayer).getCellWidth(), jcall!(tiledLayer).getCellHeight()),); jcall!(java_receiver).addEndPathFindingNode(java_arguments.0, java_arguments.1); };
                    } else {
                        jcall!(self.pathFindingInfoFactory).addEndPathFindingNode(self.pathFindingInfo.clone(), cellPosition.clone());
                    }
                }
                let mut raceTrackGeographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>> = jcall!(self.geographicMapInterface).getGeographicMapCellTypeFactory();
                let mut geographicMapCellTypeFactory: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::GeographicMapCellTypeFactory::GeographicMapCellTypeFactoryDyn>>> = GeographicMapCellTypeFactory::getInstance();
                if jcall!(raceTrackGeographicMapCellTypeFactory).isPath(jcall!(geographicMapCellTypeFactory).get(geographicCellType.clone())) {
                    jcall!(RaceTrackRoadsGeographicMapCellHistoryFactory::RaceTrackRoadsGeographicMapCellHistoryFactory::getInstance()).track(cellPosition.clone());
                } else {
                }
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                let mut commonSeps: Option<Rc<RefCell<CommonSeps>>> = CommonSeps::getInstance();
                jcall!(({ let java_field = jcall!(self.pathFindingInfoFactory).as_BasePathFindingInfoFactory_mut().logUtil.clone(); java_field })).put(jcall!(StringMaker::new()).append(({ let java_field = jcall!(commonSeps).BRACKET_OPEN.clone(); java_field }).clone()).appendint(row.clone()).append(({ let java_field = jcall!(commonSeps).BRACKET_CLOSE.clone(); java_field }).clone()).append(({ let java_field = jcall!(commonSeps).BRACKET_OPEN.clone(); java_field }).clone()).appendint(column.clone()).append(String::from("] in [")).appendint((self.mapArray.len() as i32).clone()).append(({ let java_field = jcall!(commonSeps).BRACKET_CLOSE.clone(); java_field }).clone()).append(({ let java_field = jcall!(commonSeps).BRACKET_OPEN.clone(); java_field }).clone()).appendint((self.mapArray[(0) as usize].len() as i32).clone()).append(({ let java_field = jcall!(commonSeps).BRACKET_CLOSE.clone(); java_field }).clone()).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("visit"), crate::java_into_object(e.clone()));
                panic!("{:?}", e);
                }
            }
        }
}


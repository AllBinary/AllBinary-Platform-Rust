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
use crate::javax::microedition::lcdui::Canvas::Canvas;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::InputFeatureFactory::InputFeatureFactory;
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::game::layer::AllBinaryGameLayerManager::AllBinaryGameLayerManager;
use crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayer;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::layer::event::ScrollMapEvent::ScrollMapEvent;
use crate::org::allbinary::layer::event::ScrollMapEventHandler::ScrollMapEventHandler;
use crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMap;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;
use super::PlayerGameInput::PlayerGameInput;
use super::GameInputProcessor::GameInputProcessor;
use super::ScrollMapUpGameInputProcessor::ScrollMapUpGameInputProcessor;
use super::ScrollMapDownGameInputProcessor::ScrollMapDownGameInputProcessor;
use super::ScrollMapRightGameInputProcessor::ScrollMapRightGameInputProcessor;
use super::ScrollMapLeftGameInputProcessor::ScrollMapLeftGameInputProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ScrollMapPlayerGameInput {
    pub base: PlayerGameInput,
    pub inputProcessorArray: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>>>,
    pub border: i32,
    pub inputList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>,
    pub isSingleKeyProcessing: bool,
    pub geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>,
    pub maxBottom: i32,
    pub maxRight: i32,
    pub scrollMapEvent: Option<Rc<RefCell<ScrollMapEvent>>>,
}

impl crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface for ScrollMapPlayerGameInput {
    fn onDownGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onDownGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface for ScrollMapPlayerGameInput {
}
impl crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface for ScrollMapPlayerGameInput {
    fn onPressGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onPressGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface for ScrollMapPlayerGameInput {
    fn onUpGameKeyEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onUpGameKeyEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for ScrollMapPlayerGameInput {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput::onEvent(crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn::as_PlayerGameInput_mut(self), p1) }
}

impl ScrollMapPlayerGameInput {
    

    pub fn new_struct(mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(geographicMapInterface, list, playerInputId);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32) {
        let this: &mut Self = self;
    this.base = PlayerGameInput::new_struct(list.clone(), BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayListD::BasicArrayListDDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>), playerInputId.clone());
        this.inputProcessorArray = vec![None; (({ let java_field = jcall!(InputFactory::InputFactory::getInstance()).MAX.clone(); java_field })) as usize];
        this.border = 150;
        this.isSingleKeyProcessing = ({ let java_value = jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_REPEAT_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>)); java_value }) || jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(InputFeatureFactory::getInstance()).SINGLE_KEY_PRESS.clone(); java_field }).clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::Feature::FeatureDyn>>));
        this.scrollMapEvent = ScrollMapEvent::new(crate::java_into_object(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::ScrollMapPlayerGameInput::ScrollMapPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*this))));
        // super(...) is in the struct literal above
        this.initInputProcessors();
        this.geographicMapInterface = geographicMapInterface.clone();
        this.inputList = list.clone();
        this.init();
    }

    pub fn new(mut geographicMapInterface: Option<Rc<RefCell<dyn crate::org::allbinary::media::graphics::geography::map::BasicGeographicMap::BasicGeographicMapDyn>>>, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut playerInputId: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(geographicMapInterface, list, playerInputId);
        this
    }
    

    // throws Exception
    pub fn r#move(&mut self, mut dx: i32, mut dy: i32) {
        let mut terrainTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) };
        jcall!(terrainTiledLayer).moveDXY(-dx, -dy);
        jcall!(self.scrollMapEvent).setDxDy(-dx, -dy);
        { let java_arguments = (self.scrollMapEvent.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>),); crate::org::allbinary::logic::util::event::handler::BasicEventHandlerInterface::BasicEventHandlerInterface::fireEvent(jcall!(ScrollMapEventHandler::getInstance()), java_arguments.0) };
    }
    

    pub fn init(&mut self) {
        self.maxBottom = self.getSpecialHeight();
        self.maxRight = self.getSpecialWidth();
    }
    

    // throws Exception
    pub fn scrollMiddleX(&mut self) {
        let mut terrainTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) };
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        { let java_arguments = (-{ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!(terrainTiledLayer)) }, 0,); self.r#move(java_arguments.0, java_arguments.1) };
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(terrainTiledLayer)) }; java_value }) < jcall!(displayInfo).getLastWidth() {
            let mut diffX: i32 = ((({ let java_value = jcall!(displayInfo).getLastWidth(); java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(terrainTiledLayer)) }) >> 1);
            self.r#move(-diffX, 0);
        } else {
            let mut diffX: i32 = ((({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(terrainTiledLayer)) }; java_value }) - jcall!(displayInfo).getLastWidth()) >> 1);
            self.r#move(diffX.clone(), 0);
        }
    }
    

    // throws Exception
    pub fn scrollY(&mut self, mut anchor: i32) {
        let mut terrainTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) };
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        if anchor == crate::javax::microedition::lcdui::Graphics::Graphics_TOP.with(Clone::clone) {
            jcall!(self.logUtil).putF(String::from("Top"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("scrollY"));
        } else if anchor == crate::javax::microedition::lcdui::Graphics::Graphics_BOTTOM.with(Clone::clone) {
            jcall!(self.logUtil).putF(String::from("Bottom"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("scrollY"));
            let mut diffY: i32 = (({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(terrainTiledLayer)) }; java_value }) - jcall!(displayInfo).getLastHeight());
            self.r#move(0, diffY.clone());
        } else if anchor == crate::javax::microedition::lcdui::Graphics::Graphics_VCENTER.with(Clone::clone) {
            jcall!(self.logUtil).putF(String::from("Center"), crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("scrollY"));
            let mut diffY: i32 = (({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(terrainTiledLayer)) }; java_value }) - jcall!(displayInfo).getLastHeight()) / 2;
            self.r#move(0, diffY.clone());
        } else {
            { eprintln!("java.lang.Exception: {}", String::from("No Such Anchor Supported")); return; }
        }
    }
    

    // throws Exception
    pub fn up(&mut self) {
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) } - 10;
        if self.keepOnMapMinY(y.clone()) {
            self.r#move(0, -10);
        }
    }
    

    // throws Exception
    pub fn down(&mut self) {
        let mut y: i32 = -{ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) } + 10;
        if self.keepOnMapMaxY(y.clone()) {
            self.r#move(0, 10);
        }
    }
    

    // throws Exception
    pub fn right(&mut self) {
        let mut x: i32 = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) } + 10;
        if self.keepOnMapMinX(x.clone()) {
            self.r#move(10, 0);
        }
    }
    

    // throws Exception
    pub fn left(&mut self) {
        let mut x: i32 = -{ let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) } - 10;
        if self.keepOnMapMaxX(x.clone()) {
            self.r#move(-10, 0);
        }
    }
    

    pub fn initInputProcessors(&mut self) {
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_UP.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = ScrollMapUpGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::ScrollMapPlayerGameInput::ScrollMapPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_DOWN.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = ScrollMapDownGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::ScrollMapPlayerGameInput::ScrollMapPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM9.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = ScrollMapRightGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::ScrollMapPlayerGameInput::ScrollMapPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        { let java_index = (crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM7.with(Clone::clone)) as usize; self.inputProcessorArray[java_index] = ScrollMapLeftGameInputProcessor::new(crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::ScrollMapPlayerGameInput::ScrollMapPlayerGameInput>(crate::java::lang::JavaSelf::java_self_address(&*self))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>); };
        crate::org::allbinary::game::input::GameInputProcessorUtil::GameInputProcessorUtil::init(&mut self.inputProcessorArray);
    }
    

    // throws Exception
    pub fn processInputKey(&mut self, mut key: i32) {
        { let java_receiver = self.inputProcessorArray[(key) as usize].clone(); let java_arguments = ({ let java_argument = AllBinaryGameLayerManager::getNullInstance().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>); java_argument }, crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent_NONE.with(Clone::clone).clone(),); jcall!(java_receiver).processEvent(java_arguments.0, java_arguments.1); };
    }
    

    // throws Exception
    pub fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(self.inputList)) };
            let mut key: i32 = 0;
            for index in (0..size) {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(self.inputList), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<GameKeyEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<GameKeyEvent>>>>().expect("ClassCastException").clone() }) };
                key = { let java_value = (jcall!(gameKeyEvent).getKey()).clone(); java_value };
                self.processInputKey(key.clone());
            }
            if self.isSingleKeyProcessing {
                self.clear();
            } else {
                self.update();
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(self.logUtil).put(({ let java_field = jcall!(self.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(self.gameInputStrings).PROCESS_INPUT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }
    

    pub fn getSpecialHeight(&mut self) -> i32 {
        let mut terrainTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) };
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(terrainTiledLayer)) }; java_value }) > jcall!(displayInfo).getLastHeight() {
            return ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(terrainTiledLayer)) }; java_value }) - jcall!(displayInfo).getLastHeight();
        } else {
            return ({ let java_value = ({ let java_value = jcall!(displayInfo).getLastHeight(); java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getHeight(jcall!(terrainTiledLayer)) }; java_value }) + jcall!(terrainTiledLayer).getCellHeight();
        }
    }
    

    pub fn getSpecialWidth(&mut self) -> i32 {
        let mut terrainTiledLayer: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::AllBinaryTiledLayer::AllBinaryTiledLayerDyn>>> = { let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) };
        let mut displayInfo: Option<Rc<RefCell<DisplayInfoSingleton>>> = DisplayInfoSingleton::getInstance();
        if ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(terrainTiledLayer)) }; java_value }) > jcall!(displayInfo).getLastWidth() {
            return ({ let java_value = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(terrainTiledLayer)) }; java_value }) - jcall!(displayInfo).getLastWidth();
        } else {
            return ({ let java_value = ({ let java_value = jcall!(displayInfo).getLastWidth(); java_value }) - { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getWidth(jcall!(terrainTiledLayer)) }; java_value }) + jcall!(terrainTiledLayer).getCellWidth();
        }
    }
    

    pub fn keepOnMapMaxY(&mut self, mut newY: i32) -> bool {
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) };
        if y > self.maxBottom + self.border {
            return false;
        } else {
            return true;
        }
    }
    

    pub fn keepOnMapMinY(&mut self, mut newY: i32) -> bool {
        let mut y: i32 = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getYP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) };
        if y < -self.border {
            return false;
        } else {
            return true;
        }
    }
    

    pub fn keepOnMapMaxX(&mut self, mut newX: i32) -> bool {
        let mut x: i32 = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) };
        if x < -self.maxRight - self.border {
            return false;
        } else {
            return true;
        }
    }
    

    pub fn keepOnMapMinX(&mut self, mut newX: i32) -> bool {
        let mut x: i32 = { let java_arguments = (); crate::org::allbinary::layer::Layer::LayerDyn::getXP(jcall!({ let java_arguments = (); crate::org::allbinary::media::graphics::geography::map::SimpleGeographicMap::SimpleGeographicMapDyn::getAllBinaryTiledLayer(jcall!(self.geographicMapInterface)) })) };
        if x > self.border {
            return false;
        } else {
            return true;
        }
    }
    

    // throws Exception
    pub fn processInputOnReference(mut sharedReceiver: Option<Rc<RefCell<ScrollMapPlayerGameInput>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(({ let java_field = jcall!(sharedReceiver).inputList.clone(); java_field }))) };
            let mut key: i32 = 0;
            for index in (0..size) {
                let mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>> = { let java_object = ({ let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(({ let java_field = jcall!(sharedReceiver).inputList.clone(); java_field })), java_arguments.0) }).clone(); java_object.as_ref().and_then(|object| { let boxed = object.borrow(); if let Some(parent) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>>() { return parent.as_ref().map(|_| crate::java::lang::JavaSelf::java_interface_cast::<GameKeyEvent, _>(parent).expect("ClassCastException: incompatible Java class")); } boxed.downcast_ref::<Option<Rc<RefCell<GameKeyEvent>>>>().expect("ClassCastException").clone() }) };
                key = { let java_value = (jcall!(gameKeyEvent).getKey()).clone(); java_value };
                jcall!(sharedReceiver).processInputKey(key.clone());
            }
            if ({ let java_field = jcall!(sharedReceiver).isSingleKeyProcessing.clone(); java_field }) {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::clear(jcall!(sharedReceiver)) };
            } else {
                { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::update(jcall!(sharedReceiver)) };
            }
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(({ let java_field = jcall!(sharedReceiver).logUtil.clone(); java_field })).put(({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).commonStrings.clone(); java_field })).EXCEPTION.clone(); java_field }).clone(), crate::java::lang::JavaSelf::java_box_reference(sharedReceiver.clone()), ({ let java_field = jcall!(({ let java_field = jcall!(sharedReceiver).gameInputStrings.clone(); java_field })).PROCESS_INPUT.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::DownGameKeyEventListenerInterface::DownGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::GameKeyEventListenerInterface::GameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::PressGameKeyEventListenerInterface::PressGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::event::UpGameKeyEventListenerInterface::UpGameKeyEventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ScrollMapPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollMapPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " ScrollMapPlayerGameInput PlayerGameInput GameInput ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInput::GameInputDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: PlayerGameInput::default_struct(),
            inputProcessorArray: Vec::new(),
            border: 0,
            inputList: None,
            isSingleKeyProcessing: false,
            geographicMapInterface: None,
            maxBottom: 0,
            maxRight: 0,
            scrollMapEvent: None,
        }
    }
}
impl std::ops::Deref for ScrollMapPlayerGameInput {
    type Target = PlayerGameInput;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for ScrollMapPlayerGameInput {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::GameInput::GameInputDyn for ScrollMapPlayerGameInput {
    fn as_GameInput(&self) -> &crate::org::allbinary::game::input::GameInput::GameInput { &self.base.base }
    fn as_GameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::GameInput::GameInput { &mut self.base.base }
}
impl crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn for ScrollMapPlayerGameInput {
    fn as_PlayerGameInput(&self) -> &crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &self.base }
    fn as_PlayerGameInput_mut(&mut self) -> &mut crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInput { &mut self.base }
}



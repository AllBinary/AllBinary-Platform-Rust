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
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::logic::system::security::licensing::LockedFeatureNotificationUtil::LockedFeatureNotificationUtil;
use crate::org::allbinary::logic::system::security::licensing::LockedUtil::LockedUtil;
use crate::org::allbinary::canvas::Processor::Processor;
use crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvas;
use crate::org::allbinary::game::displayable::canvas::PreGameSelectorPaintable::PreGameSelectorPaintable;
use crate::org::allbinary::game::input::event::GameKeyEventHandler::GameKeyEventHandler;
use crate::org::allbinary::game::input::event::GameKeyEventUtil::GameKeyEventUtil;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::allbinary::media::audio::SecondaryPlayerQueueFactory::SecondaryPlayerQueueFactory;
use crate::org::allbinary::media::audio::SelectSound::SelectSound;
use crate::org::allbinary::media::graphics::geography::map::racetrack::MultiLevelRaceTrackGeographicMapInterfaceFactoryInterface::MultiLevelRaceTrackGeographicMapInterfaceFactoryInterface;
use crate::org::allbinary::thread::ABRunnable::ABRunnable;
use crate::org::allbinary::thread::ThreadObjectUtil::ThreadObjectUtil;
use crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelper;
use crate::java::lang::Exception::*;
use super::GameInputProcessorInterface::GameInputProcessorInterface;
use super::PlayerGameInputCompositeInterface::PlayerGameInputCompositeInterface;
use super::PlayerGameInput::PlayerGameInput;
use super::GameInputProcessorComposite::GameInputProcessorComposite;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MapSelectionGameInputProcessor {
    pub base: Processor,
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>,
    pub raceTrackGeographicMapInterfaceFactoryInterface: Option<Rc<RefCell<dyn MultiLevelRaceTrackGeographicMapInterfaceFactoryInterface>>>,
    pub preGameSelectorPaintable: Option<Rc<RefCell<PreGameSelectorPaintable>>>,
    pub inputTimeHelper: Option<Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>>,
    pub playerGameInput: Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>>,
    pub lockedIndex: i32,
    pub abRunnable: Option<Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>>,
}

impl GameInputProcessorInterface for MapSelectionGameInputProcessor {
    fn onInput(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) { Self::onInput(self, list) }
}
impl PlayerGameInputCompositeInterface for MapSelectionGameInputProcessor {
    fn getPlayerGameInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>> { Self::getPlayerGameInput(self) }
}
impl crate::org::allbinary::game::input::GameInputInterface::GameInputInterface for MapSelectionGameInputProcessor {
    fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) { Self::processInput(self, layerManager) }
    fn initInputProcessors(&mut self) { Self::initInputProcessors(self) }
}
impl crate::org::allbinary::layer::NamedInterface::NamedInterface for MapSelectionGameInputProcessor {
    fn getName(&mut self) -> String { Self::getName(self) }
}

impl MapSelectionGameInputProcessor {
    

    pub fn new_struct(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut raceTrackGeographicMapInterfaceFactoryInterface: Option<Rc<RefCell<dyn MultiLevelRaceTrackGeographicMapInterfaceFactoryInterface>>>, mut mapSelectorPaintable: Option<Rc<RefCell<PreGameSelectorPaintable>>>, mut lockedIndex: i32) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(gameCanvas, raceTrackGeographicMapInterfaceFactoryInterface, mapSelectorPaintable, lockedIndex);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut raceTrackGeographicMapInterfaceFactoryInterface: Option<Rc<RefCell<dyn MultiLevelRaceTrackGeographicMapInterfaceFactoryInterface>>>, mut mapSelectorPaintable: Option<Rc<RefCell<PreGameSelectorPaintable>>>, mut lockedIndex: i32) {
        let this: &mut Self = self;
    this.base = Processor::new_struct();
        this.logUtil = LogUtil::getInstance();
        this.inputTimeHelper = TimeDelayHelper::new(650).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::time::TimeDelayHelper::TimeDelayHelperDyn>>);
        this.abRunnable = MapSelectionRunnable::new(this as *const Self as *mut Self, crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::MapSelectionGameInputProcessor::MapSelectionGameInputProcessor>(crate::java::lang::JavaSelf::java_self_address(&*this)), crate::java::lang::JavaSelf::java_self::<crate::org::allbinary::game::input::MapSelectionGameInputProcessor::MapSelectionGameInputProcessor>(crate::java::lang::JavaSelf::java_self_address(&*this))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>);
        this.gameCanvas = gameCanvas.clone();
        this.raceTrackGeographicMapInterfaceFactoryInterface = raceTrackGeographicMapInterfaceFactoryInterface.clone();
        this.preGameSelectorPaintable = mapSelectorPaintable.clone();
        this.playerGameInput = GameInputProcessorComposite::new(String::from("Map Selection"), crate::java::lang::JavaSelf::java_self::<dyn crate::org::allbinary::game::input::GameInputProcessorInterface::GameInputProcessorInterface>(crate::java::lang::JavaSelf::java_self_object_address(crate::java::lang::JavaSelf::java_self_address(&*this)))).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>);
        this.lockedIndex = lockedIndex.clone();
    }

    pub fn new(mut gameCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn>>>, mut raceTrackGeographicMapInterfaceFactoryInterface: Option<Rc<RefCell<dyn MultiLevelRaceTrackGeographicMapInterfaceFactoryInterface>>>, mut mapSelectorPaintable: Option<Rc<RefCell<PreGameSelectorPaintable>>>, mut lockedIndex: i32) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(gameCanvas, raceTrackGeographicMapInterfaceFactoryInterface, mapSelectorPaintable, lockedIndex);
        this
    }
    

    // throws Exception
    pub fn process(&mut self) {
        { let java_arguments = (); crate::org::allbinary::game::input::GameInput::GameInputDyn::update(jcall!(self.getPlayerGameInput())) };
    }
    

    // throws Exception
    pub fn onInput(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) {
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(jcall!(list)) };
        for index in (0..size) {
            let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = { let java_arguments = (index.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::get(jcall!(list), java_arguments.0) };
            let mut key: i32 = GameKeyEventUtil::getKey(anyType.clone());
            if key == crate::javax::microedition::lcdui::Canvas::Canvas_LEFT.with(Clone::clone) || key == crate::javax::microedition::lcdui::Canvas::Canvas_RIGHT.with(Clone::clone) || key == crate::javax::microedition::lcdui::Canvas::Canvas_UP.with(Clone::clone) || key == crate::javax::microedition::lcdui::Canvas::Canvas_DOWN.with(Clone::clone) {
                if jcall!(self.inputTimeHelper).isTimeTNT() {
                    jcall!(SecondaryPlayerQueueFactory::getInstance()).add({ let java_argument = SelectSound::getInstance(); java_argument });
                    jcall!({ let receiver = jcall!(self.preGameSelectorPaintable).getPreGameSelectionForm(); receiver }).processInputKey(key.clone());
                    break;
                }
            } else if key == crate::javax::microedition::lcdui::Canvas::Canvas_KEY_NUM0.with(Clone::clone) {
                let mut selectedIndex: i32 = { let java_arguments = (); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::getSelectedIndex(jcall!({ let receiver = jcall!(self.preGameSelectorPaintable).getPreGameSelectionForm(); receiver })) };
                if selectedIndex < self.lockedIndex || !jcall!(LockedUtil::getInstance()).isLocked() {
                    if !{ let java_arguments = (); crate::org::allbinary::thread::ABRunnable::ABRunnableDyn::isRunning(jcall!(self.abRunnable)) } {
                        { let java_arguments = (true,); crate::org::allbinary::thread::ABRunnable::ABRunnableDyn::setRunning(jcall!(self.abRunnable), java_arguments.0) };
                        jcall!(ThreadObjectUtil::getInstance()).processThread(self.abRunnable.clone().map(|_java_reference| -> Rc<RefCell<dyn crate::Runnable>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }));
                    }
                    break;
                } else {
                    jcall!(LockedFeatureNotificationUtil::getInstance()).fire();
                }
            }
            { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::clear(jcall!(list)) };
        }
    }
    

    // throws Exception
    pub fn processInput(&mut self, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
    }
    

    pub fn initInputProcessors(&mut self) {
    }
    

    pub fn getName(&mut self) -> String {
        return self.toString();
    }
    

    pub fn getPlayerGameInput(&mut self) -> Option<Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInput::PlayerGameInputDyn>>> {
        return self.playerGameInput.clone();
    }
    

    // throws Exception
    pub fn processInputOnReference(mut sharedReceiver: Option<Rc<RefCell<MapSelectionGameInputProcessor>>>, mut layerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>) {
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn GameInputProcessorInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn GameInputProcessorInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn PlayerGameInputCompositeInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn PlayerGameInputCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInputInterface::GameInputInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputInterface::GameInputInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::layer::NamedInterface::NamedInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::PlayerGameInputCompositeInterface::PlayerGameInputCompositeInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " MapSelectionGameInputProcessor Processor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " MapSelectionGameInputProcessor Processor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::canvas::Processor::ProcessorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: Processor::default_struct(),
            logUtil: None,
            gameCanvas: None,
            raceTrackGeographicMapInterfaceFactoryInterface: None,
            preGameSelectorPaintable: None,
            inputTimeHelper: None,
            playerGameInput: None,
            lockedIndex: 0,
            abRunnable: None,
        }
    }
}
impl std::ops::Deref for MapSelectionGameInputProcessor {
    type Target = Processor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MapSelectionGameInputProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::canvas::Processor::ProcessorDyn for MapSelectionGameInputProcessor {
    fn as_Processor(&self) -> &crate::org::allbinary::canvas::Processor::Processor { &self.base }
    fn as_Processor_mut(&mut self) -> &mut crate::org::allbinary::canvas::Processor::Processor { &mut self.base }
    fn process(&mut self) { Self::process(self) }
}


pub struct MapSelectionRunnable {
    pub base: ABRunnable,
    pub inputProcessor: Option<Rc<RefCell<MapSelectionGameInputProcessor>>>,
    pub jouter: *mut MapSelectionGameInputProcessor,
    pub jouter_rc: Option<Rc<RefCell<MapSelectionGameInputProcessor>>>,
}

impl crate::org::allbinary::thread::RunnableInterface::RunnableInterface for MapSelectionRunnable {
    fn isRunning(&mut self) -> bool { crate::org::allbinary::thread::ABRunnable::ABRunnable::isRunning(crate::org::allbinary::thread::ABRunnable::ABRunnableDyn::as_ABRunnable_mut(self)) }
    fn setRunning(&mut self, p1: bool) { crate::org::allbinary::thread::ABRunnable::ABRunnable::setRunning(crate::org::allbinary::thread::ABRunnable::ABRunnableDyn::as_ABRunnable_mut(self), p1) }
    fn setThread(&mut self, p1: Option<Rc<RefCell<crate::java::lang::Thread::Thread>>>) { crate::org::allbinary::thread::ABRunnable::ABRunnable::setThread(crate::org::allbinary::thread::ABRunnable::ABRunnableDyn::as_ABRunnable_mut(self), p1) }
}
impl crate::Runnable for MapSelectionRunnable {
    fn run(&mut self) { Self::run(self) }
}

impl MapSelectionRunnable {
        

        pub fn new_struct(jouter: *mut MapSelectionGameInputProcessor, jouter_rc: Option<Rc<RefCell<MapSelectionGameInputProcessor>>>, mut inputProcessor: Option<Rc<RefCell<MapSelectionGameInputProcessor>>>) -> Self {
            let mut this = Self {
            base: ABRunnable::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            inputProcessor: None,
            };
            this.inputProcessor = inputProcessor.clone();
            this
        }

        pub fn new(jouter: *mut MapSelectionGameInputProcessor, jouter_rc: Option<Rc<RefCell<MapSelectionGameInputProcessor>>>, mut inputProcessor: Option<Rc<RefCell<MapSelectionGameInputProcessor>>>) -> Option<Rc<RefCell<Self>>> {
            Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), inputProcessor)))))
        }
        

        pub fn run(&mut self) {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.setRunning(true);
                jcall!(SecondaryPlayerQueueFactory::getInstance()).add({ let java_argument = SelectSound::getInstance(); java_argument });
                let mut track: i32 = { let java_arguments = (); crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::getSelectedIndex(jcall!({ let receiver = jcall!(({ let java_field = jcall!(self.inputProcessor).preGameSelectorPaintable.clone(); java_field })).getPreGameSelectionForm(); receiver })) } + 1;
                let mut wave: i32 = jcall!(({ let java_field = jcall!(self.inputProcessor).raceTrackGeographicMapInterfaceFactoryInterface.clone(); java_field })).getFirstWaveWithTrack(track.clone());
                jcall!({ let receiver = jcall!({ let java_arguments = (); crate::org::allbinary::game::displayable::canvas::AllBinaryGameCanvas::AllBinaryGameCanvasDyn::getLayerManager(jcall!(({ let java_field = jcall!(self.inputProcessor).gameCanvas.clone(); java_field }))) }).getGameInfo(); receiver }).setCurrentLevel(wave.clone());
                jcall!(({ let java_field = jcall!(self.inputProcessor).gameCanvas.clone(); java_field })).buildGameInit(false);
                jcall!(GameKeyEventHandler::getInstance()).removeListener({ let java_argument = jcall!(self.inputProcessor).getPlayerGameInput().map(|_java_reference| -> Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>> { let source = Some(_java_reference); crate::java::lang::JavaSelf::java_interface_register(&source); crate::java::lang::JavaSelf::java_interface_cast(&source).expect("ClassCastException: incompatible Java interface") }); java_argument });
                self.setRunning(false);
            })) {
                Ok(_) => {}
                Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

                self.setRunning(false);
                let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
                let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
                jcall!(logUtil).put(({ let java_field = jcall!(commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(commonStrings).RUN.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
                }
            }
        }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::RunnableInterface::RunnableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::Runnable>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::Runnable>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " MapSelectionRunnable ABRunnable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " MapSelectionRunnable ABRunnable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::thread::ABRunnable::ABRunnableDyn>>));
        }
        this
    }
}
impl std::ops::Deref for MapSelectionRunnable {
    type Target = ABRunnable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MapSelectionRunnable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::thread::ABRunnable::ABRunnableDyn for MapSelectionRunnable {
    fn as_ABRunnable(&self) -> &crate::org::allbinary::thread::ABRunnable::ABRunnable { &self.base }
    fn as_ABRunnable_mut(&mut self) -> &mut crate::org::allbinary::thread::ABRunnable::ABRunnable { &mut self.base }
    fn run(&mut self) { Self::run(self) }
}



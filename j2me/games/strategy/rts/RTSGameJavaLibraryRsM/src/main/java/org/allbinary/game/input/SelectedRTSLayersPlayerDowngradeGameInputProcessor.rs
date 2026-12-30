// 
// AllBinary Open License Version 1 
// Copyright (c) 2003 AllBinary 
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
use crate::org::allbinary::game::input::event::GameKeyEvent::GameKeyEvent;
use crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManager;
use crate::java::lang::Exception::*;
use super::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessor;
use super::SelectedRTSLayersPlayerGameInput::SelectedRTSLayersPlayerGameInput;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct SelectedRTSLayersPlayerDowngradeGameInputProcessor {
    pub base: SelectedRTSLayersPlayerGameInputProcessor,
}


impl SelectedRTSLayersPlayerDowngradeGameInputProcessor {
    

    pub fn new_struct(mut selectedRTSLayersPlayerGameInput: Option<Rc<RefCell<SelectedRTSLayersPlayerGameInput>>>) -> Self {
        let mut this = Self {
            base: SelectedRTSLayersPlayerGameInputProcessor::new_struct(selectedRTSLayersPlayerGameInput.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut selectedRTSLayersPlayerGameInput: Option<Rc<RefCell<SelectedRTSLayersPlayerGameInput>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(selectedRTSLayersPlayerGameInput)))))
    }
    

    // throws Exception
    pub fn processEvent(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) {
        jcall!(self.selectedRTSLayersPlayerGameInput).downgrade();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " SelectedRTSLayersPlayerDowngradeGameInputProcessor SelectedRTSLayersPlayerGameInputProcessor GameInputProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " SelectedRTSLayersPlayerDowngradeGameInputProcessor SelectedRTSLayersPlayerGameInputProcessor GameInputProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " SelectedRTSLayersPlayerDowngradeGameInputProcessor SelectedRTSLayersPlayerGameInputProcessor GameInputProcessor ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: SelectedRTSLayersPlayerGameInputProcessor::default_struct(),
        }
    }
}
impl std::ops::Deref for SelectedRTSLayersPlayerDowngradeGameInputProcessor {
    type Target = SelectedRTSLayersPlayerGameInputProcessor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for SelectedRTSLayersPlayerDowngradeGameInputProcessor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessorDyn for SelectedRTSLayersPlayerDowngradeGameInputProcessor {
    fn as_SelectedRTSLayersPlayerGameInputProcessor(&self) -> &crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessor { &self.base }
    fn as_SelectedRTSLayersPlayerGameInputProcessor_mut(&mut self) -> &mut crate::org::allbinary::game::input::SelectedRTSLayersPlayerGameInputProcessor::SelectedRTSLayersPlayerGameInputProcessor { &mut self.base }
}
impl crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessorDyn for SelectedRTSLayersPlayerDowngradeGameInputProcessor {
    fn as_GameInputProcessor(&self) -> &crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessor { &self.base.base }
    fn as_GameInputProcessor_mut(&mut self) -> &mut crate::org::allbinary::game::input::GameInputProcessor::GameInputProcessor { &mut self.base.base }
    fn processEvent(&mut self, mut allbinaryLayerManager: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayerManager::AllBinaryLayerManagerDyn>>>, mut gameKeyEvent: Option<Rc<RefCell<GameKeyEvent>>>) { Self::processEvent(self, allbinaryLayerManager, gameKeyEvent) }
}



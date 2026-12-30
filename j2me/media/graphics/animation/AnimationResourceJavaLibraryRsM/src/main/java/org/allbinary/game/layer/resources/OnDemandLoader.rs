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
// package org.allbinary.game.layer.resources
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactory;
use crate::org::allbinary::game::configuration::feature::Features::Features;
use crate::org::allbinary::game::configuration::feature::MainFeatureFactory::MainFeatureFactory;
use crate::org::allbinary::game::layer::GameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory::GameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory;
use crate::org::allbinary::game::layer::LayerPlacementInterfaceBasicArrayListFactoryInterface::LayerPlacementInterfaceBasicArrayListFactoryInterface;
use crate::org::allbinary::game::resource::ResourceLoadingLevelFactory::ResourceLoadingLevelFactory;
use crate::org::allbinary::image::ImageCache::ImageCache;
use crate::org::allbinary::logic::communication::log::PreLogUtil::PreLogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::OnDemandResourcesFactory::OnDemandResourcesFactory;
use super::OnDemandResources::OnDemandResources;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct OnDemandLoader {
    pub onDemandResourcesFactory: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::OnDemandResourcesFactory::OnDemandResourcesFactoryDyn>>>,
    pub gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory: Option<Rc<RefCell<dyn GameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory>>>,
    pub resourceAnimationInterfaceFactoryInterfaceFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OnDemandLoader
impl crate::java::lang::JavaCycles::JavaTrace for OnDemandLoader {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.onDemandResourcesFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.resourceAnimationInterfaceFactoryInterfaceFactory, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.onDemandResourcesFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.resourceAnimationInterfaceFactoryInterfaceFactory);
    }
}


impl OnDemandLoader {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut onDemandResourcesFactory: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::OnDemandResourcesFactory::OnDemandResourcesFactoryDyn>>>, mut gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory: Option<Rc<RefCell<dyn GameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory>>>, mut resourceAnimationInterfaceFactoryInterfaceFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>>>) -> Self {
        let mut this = Self {
            onDemandResourcesFactory: None,
            gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory: None,
            resourceAnimationInterfaceFactoryInterfaceFactory: None,
        };
        this.onDemandResourcesFactory = onDemandResourcesFactory.clone();
        this.gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory = gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory.clone();
        this.resourceAnimationInterfaceFactoryInterfaceFactory = resourceAnimationInterfaceFactoryInterfaceFactory.clone();
        this
    }

    pub fn new(mut onDemandResourcesFactory: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::OnDemandResourcesFactory::OnDemandResourcesFactoryDyn>>>, mut gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory: Option<Rc<RefCell<dyn GameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory>>>, mut resourceAnimationInterfaceFactoryInterfaceFactory: Option<Rc<RefCell<dyn crate::org::allbinary::animation::resource::BaseResourceAnimationInterfaceFactoryInterfaceFactory::BaseResourceAnimationInterfaceFactoryInterfaceFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(onDemandResourcesFactory, gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory, resourceAnimationInterfaceFactoryInterfaceFactory)))))
    }
    

    // throws Exception
    pub fn init(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut level: i32, mut loadingString: String) {
        let mut resourceLoadingLevelFactory: Option<Rc<RefCell<ResourceLoadingLevelFactory>>> = ResourceLoadingLevelFactory::getInstance();
        if jcall!(Features::getInstance()).isFeature(({ let java_field = jcall!(MainFeatureFactory::getInstance()).LOAD_ALL.clone(); java_field }).clone()) {
            if jcall!(self.resourceAnimationInterfaceFactoryInterfaceFactory).isInitialized() {
                return;
            }
            self.initAll(imageCache.clone(), loadingString.clone());
        } else if level != jcall!(({ let java_field = jcall!(resourceLoadingLevelFactory).LOAD_ALL.clone(); java_field })).getLevel() {
            let mut layerPlacementInterfaceBasicArrayListFactoryInterface: Option<Rc<RefCell<dyn LayerPlacementInterfaceBasicArrayListFactoryInterface>>> = jcall!(self.gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory).getInstance(level.clone());
            self.initLevel(layerPlacementInterfaceBasicArrayListFactoryInterface.clone(), imageCache.clone(), level.clone(), loadingString.clone());
        }
    }
    

    // throws Exception
    pub fn initAll(&mut self, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut loadingString: String) {
        let mut index: i32 = 0;
        let mut portion: i32 = 120;
        let mut onDemandResources: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::OnDemandResources::OnDemandResourcesDyn>>> = None;
        {
            let mut onDemandIndex: i32 = jcall!(self.onDemandResourcesFactory).size();
            while { onDemandIndex -= 1; onDemandIndex } >= 0 {
            onDemandResources = { let java_value = (jcall!(self.onDemandResourcesFactory).remove(onDemandIndex.clone())).clone(); java_value };
            if !match (&onDemandResources, &crate::org::allbinary::game::layer::resources::OnDemandResources::OnDemandResources_NULL_ON_DEMAND_RESOURCES.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                index = { let java_value = (jcall!(onDemandResources).initAt(imageCache.clone(), self.resourceAnimationInterfaceFactoryInterfaceFactory.clone(), portion.clone(), loadingString.clone(), index.clone())).clone(); java_value };
            }
            }
        }
    }
    

    // throws Exception
    pub fn initLevel(&mut self, mut layerPlacementInterfaceBasicArrayListFactoryInterface: Option<Rc<RefCell<dyn LayerPlacementInterfaceBasicArrayListFactoryInterface>>>, mut imageCache: Option<Rc<RefCell<dyn crate::org::allbinary::image::ImageCache::ImageCacheDyn>>>, mut level: i32, mut loadingString: String) {
        let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
        let mut portion: i32 = 120;
        let mut index: i32 = 0;
        let mut onDemandArray: Vec<i32> = jcall!(layerPlacementInterfaceBasicArrayListFactoryInterface).getOnDemandResources();
        PreLogUtil::put({ let java_argument = jcall!(StringMaker::new()).append(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone()).appendint((onDemandArray.len() as i32).clone()).toString(); java_argument }, crate::java_into_object(String::from(std::any::type_name::<Self>())), String::from("initLevel"));
        let mut onDemandResources: Option<Rc<RefCell<dyn crate::org::allbinary::game::layer::resources::OnDemandResources::OnDemandResourcesDyn>>> = None;
        {
            let mut onDemandIndex: i32 = (onDemandArray.len() as i32).clone();
            while { onDemandIndex -= 1; onDemandIndex } >= 0 {
            onDemandResources = { let java_value = (jcall!(self.onDemandResourcesFactory).remove(onDemandArray[(onDemandIndex) as usize].clone())).clone(); java_value };
            if !match (&onDemandResources, &crate::org::allbinary::game::layer::resources::OnDemandResources::OnDemandResources_NULL_ON_DEMAND_RESOURCES.with(Clone::clone)) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                index = { let java_value = (jcall!(onDemandResources).initAt(imageCache.clone(), self.resourceAnimationInterfaceFactoryInterfaceFactory.clone(), portion.clone(), loadingString.clone(), index.clone())).clone(); java_value };
            }
            }
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " OnDemandLoader ");
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            onDemandResourcesFactory: None,
            gameLayerPlacementInterfaceBasicArrayListFactoryInterfaceFactory: None,
            resourceAnimationInterfaceFactoryInterfaceFactory: None,
        }
    }
}


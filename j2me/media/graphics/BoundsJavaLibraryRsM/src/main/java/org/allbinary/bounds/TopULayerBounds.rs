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
// package org.allbinary.bounds
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use super::LayerBounds::LayerBounds;
use super::BoundsVisitorInterface::BoundsVisitorInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct TopULayerBounds {
    pub base: LayerBounds,
}

impl crate::org::allbinary::bounds::event::BoundsChangeEventListener::BoundsChangeEventListener for TopULayerBounds {
    fn onBoundsChangeEvent(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::bounds::event::BoundsChangeEvent::BoundsChangeEvent>>>) { crate::org::allbinary::bounds::LayerBounds::LayerBounds::onBoundsChangeEvent(crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn::as_LayerBounds_mut(self), p1) }
}
impl crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface for TopULayerBounds {
    fn onEvent(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::logic::util::event::AllBinaryEventObject::AllBinaryEventObjectDyn>>>) { crate::org::allbinary::bounds::LayerBounds::LayerBounds::onEvent(crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn::as_LayerBounds_mut(self), p1) }
}

impl TopULayerBounds {
    

    pub fn new_struct(mut rectangle: Option<Rc<RefCell<Rectangle>>>) -> Self {
        let mut this = Self {
            base: LayerBounds::new_struct(rectangle.clone()),
        };
        // super(...) is in the struct literal above
        this
    }

    pub fn new(mut rectangle: Option<Rc<RefCell<Rectangle>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(Rc::new(RefCell::new(Self::new_struct(rectangle)))))
    }
    

    pub fn visit(&mut self, mut boundsVisitorInterface: Option<Rc<RefCell<dyn BoundsVisitorInterface>>>) {
        if ({ let java_value = jcall!(boundsVisitorInterface).getX(); java_value }) > jcall!(self.rectangle).getMaxX() {
            jcall!(boundsVisitorInterface).maxX();
        }
        if ({ let java_value = jcall!(boundsVisitorInterface).getX(); java_value }) < { let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getX(jcall!({ let receiver = jcall!(self.rectangle).getPoint(); receiver })) } {
            jcall!(boundsVisitorInterface).minX();
        }
        if ({ let java_value = jcall!(boundsVisitorInterface).getY(); java_value }) < { let java_arguments = (); crate::org::allbinary::graphics::GPoint::GPointDyn::getY(jcall!({ let receiver = jcall!(self.rectangle).getPoint(); receiver })) } {
            jcall!(boundsVisitorInterface).minY();
        }
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::bounds::event::BoundsChangeEventListener::BoundsChangeEventListener>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::bounds::event::BoundsChangeEventListener::BoundsChangeEventListener>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::logic::util::event::EventListenerInterface::EventListenerInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " TopULayerBounds LayerBounds ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::bounds::TopULayerBounds::TopULayerBoundsDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::bounds::TopULayerBounds::TopULayerBoundsDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " TopULayerBounds LayerBounds ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: LayerBounds::default_struct(),
        }
    }
}
impl std::ops::Deref for TopULayerBounds {
    type Target = LayerBounds;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for TopULayerBounds {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait TopULayerBoundsDyn: crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn {
    fn as_TopULayerBounds(&self) -> &TopULayerBounds;
    fn as_TopULayerBounds_mut(&mut self) -> &mut TopULayerBounds;
}
impl TopULayerBoundsDyn for TopULayerBounds {
    fn as_TopULayerBounds(&self) -> &TopULayerBounds { self }
    fn as_TopULayerBounds_mut(&mut self) -> &mut TopULayerBounds { self }
}

impl crate::org::allbinary::bounds::LayerBounds::LayerBoundsDyn for TopULayerBounds {
    fn as_LayerBounds(&self) -> &crate::org::allbinary::bounds::LayerBounds::LayerBounds { &self.base }
    fn as_LayerBounds_mut(&mut self) -> &mut crate::org::allbinary::bounds::LayerBounds::LayerBounds { &mut self.base }
    fn visit(&mut self, mut boundsVisitorInterface: Option<Rc<RefCell<dyn BoundsVisitorInterface>>>) { Self::visit(self, boundsVisitorInterface) }
}



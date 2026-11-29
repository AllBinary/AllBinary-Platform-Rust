// Generated Code Do Not Modify
// package org.allbinary.media.audio
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::media::PlayerListener::PlayerListener;
use crate::android::media::MediaPlayer::MediaPlayer;
use crate::org::allbinary::logic::communication::log::LogUtil::LogUtil;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::java::lang::Exception::*;
use super::AndroidMediaPlayerWrapper::AndroidMediaPlayerWrapper;
use super::OnBufferingUpdateListener::OnBufferingUpdateListener;
use super::OnPreparedListener::OnPreparedListener;
use super::OnErrorListener::OnErrorListener;
use super::OnCompletionListener::OnCompletionListener;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct AndroidMediaPlayerWrapperListener {
    pub logUtil: Option<Rc<RefCell<LogUtil>>>,
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
    pub androidMediaPlayerWrapper: Option<Rc<RefCell<AndroidMediaPlayerWrapper>>>,
    pub mOnBufferingUpdateListener: Option<Rc<RefCell<OnBufferingUpdateListener>>>,
    pub mOnPreparedListener: Option<Rc<RefCell<OnPreparedListener>>>,
    pub mOnErrorListener: Option<Rc<RefCell<OnErrorListener>>>,
    pub mOnCompletionListener: Option<Rc<RefCell<OnCompletionListener>>>,
}


impl AndroidMediaPlayerWrapperListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut androidMediaPlayerWrapper: Option<Rc<RefCell<AndroidMediaPlayerWrapper>>>) -> Self {
        let mut this = Self {
            logUtil: None,
            commonStrings: None,
            androidMediaPlayerWrapper: None,
            mOnBufferingUpdateListener: None,
            mOnPreparedListener: None,
            mOnErrorListener: None,
            mOnCompletionListener: None,
        };
        this.logUtil = LogUtil::getInstance();
        this.commonStrings = CommonStrings::getInstance();
        this.androidMediaPlayerWrapper = crate::org::allbinary::media::audio::AndroidMediaPlayerWrapper::AndroidMediaPlayerWrapper_NULL_ANDROID_MEDIA_PLAYER_WRAPPER.with(Clone::clone).clone();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            jcall!(this.logUtil).putF(({ let java_field = jcall!(this.commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone());
            this.androidMediaPlayerWrapper = androidMediaPlayerWrapper.clone();
            let mut mediaPlayer: Option<Rc<RefCell<MediaPlayer>>> = jcall!(androidMediaPlayerWrapper).getMediaPlayer();
            jcall!(mediaPlayer).setOnCompletionListener(this.mOnCompletionListener.clone());
            jcall!(mediaPlayer).setOnBufferingUpdateListener(this.mOnBufferingUpdateListener.clone());
            jcall!(mediaPlayer).setOnPreparedListener(this.mOnPreparedListener.clone());
            jcall!(mediaPlayer).setOnErrorListener(this.mOnErrorListener.clone());
        })) {
            Ok(_) => {}
            Err(e) => {
            let e: String = crate::java::lang::Exception::java_panic_message(&e);

            jcall!(this.logUtil).put(({ let java_field = jcall!(this.commonStrings).EXCEPTION.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), ({ let java_field = jcall!(this.commonStrings).CONSTRUCTOR.clone(); java_field }).clone(), crate::java_into_object(e.clone()));
            }
        }
        this
    }

    pub fn new(mut androidMediaPlayerWrapper: Option<Rc<RefCell<AndroidMediaPlayerWrapper>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Some(Rc::new(RefCell::new(Self::new_struct(androidMediaPlayerWrapper.clone()))));
        jcall!(this).mOnBufferingUpdateListener = AndroidMediaPlayerOnBufferingUpdateListener::new(Option::as_ref(&this).expect("outer object").as_ptr(), this.clone(), this.clone());
        jcall!(this).mOnPreparedListener = AndroidMediaPlayerOnPreparedListener::new(Option::as_ref(&this).expect("outer object").as_ptr(), this.clone(), this.clone());
        jcall!(this).mOnErrorListener = AndroidMediaPlayerOnErrorListener::new(Option::as_ref(&this).expect("outer object").as_ptr(), this.clone(), this.clone());
        jcall!(this).mOnCompletionListener = AndroidMediaPlayerOnCompletionListener::new(Option::as_ref(&this).expect("outer object").as_ptr(), this.clone(), this.clone());
        this
    }
}

pub struct MediaPlayerOnBufferingUpdateListener {
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}

// impl OnBufferingUpdateListener for MediaPlayerOnBufferingUpdateListener with the methods of the trait

impl MediaPlayerOnBufferingUpdateListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
        let mut this = Self {
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn onBufferingUpdate(&mut self, mut mediaPlayer: Option<Rc<RefCell<MediaPlayer>>>, mut i: i32) {
        }
}
pub trait MediaPlayerOnBufferingUpdateListenerDyn: std::any::Any {
    fn as_MediaPlayerOnBufferingUpdateListener(&self) -> &MediaPlayerOnBufferingUpdateListener;
    fn as_MediaPlayerOnBufferingUpdateListener_mut(&mut self) -> &mut MediaPlayerOnBufferingUpdateListener;
    fn onBufferingUpdate(&mut self, mut mediaPlayer: Option<Rc<RefCell<MediaPlayer>>>, mut i: i32) { MediaPlayerOnBufferingUpdateListener::onBufferingUpdate(self.as_MediaPlayerOnBufferingUpdateListener_mut(), mediaPlayer, i) }
}
impl MediaPlayerOnBufferingUpdateListenerDyn for MediaPlayerOnBufferingUpdateListener {
    fn as_MediaPlayerOnBufferingUpdateListener(&self) -> &MediaPlayerOnBufferingUpdateListener { self }
    fn as_MediaPlayerOnBufferingUpdateListener_mut(&mut self) -> &mut MediaPlayerOnBufferingUpdateListener { self }
}


pub struct MediaPlayerOnPreparedListener {
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}

// impl OnPreparedListener for MediaPlayerOnPreparedListener with the methods of the trait

impl MediaPlayerOnPreparedListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
        let mut this = Self {
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn onPrepared(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) {
        }
}
pub trait MediaPlayerOnPreparedListenerDyn: std::any::Any {
    fn as_MediaPlayerOnPreparedListener(&self) -> &MediaPlayerOnPreparedListener;
    fn as_MediaPlayerOnPreparedListener_mut(&mut self) -> &mut MediaPlayerOnPreparedListener;
    fn onPrepared(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) { MediaPlayerOnPreparedListener::onPrepared(self.as_MediaPlayerOnPreparedListener_mut(), mp) }
}
impl MediaPlayerOnPreparedListenerDyn for MediaPlayerOnPreparedListener {
    fn as_MediaPlayerOnPreparedListener(&self) -> &MediaPlayerOnPreparedListener { self }
    fn as_MediaPlayerOnPreparedListener_mut(&mut self) -> &mut MediaPlayerOnPreparedListener { self }
}


pub struct MediaPlayerOnErrorListener {
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}

// impl OnErrorListener for MediaPlayerOnErrorListener with the methods of the trait

impl MediaPlayerOnErrorListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
        let mut this = Self {
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn onError(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>, mut what: i32, mut extra: i32) -> bool {
            return false;
        }
}
pub trait MediaPlayerOnErrorListenerDyn: std::any::Any {
    fn as_MediaPlayerOnErrorListener(&self) -> &MediaPlayerOnErrorListener;
    fn as_MediaPlayerOnErrorListener_mut(&mut self) -> &mut MediaPlayerOnErrorListener;
    fn onError(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>, mut what: i32, mut extra: i32) -> bool { MediaPlayerOnErrorListener::onError(self.as_MediaPlayerOnErrorListener_mut(), mp, what, extra) }
}
impl MediaPlayerOnErrorListenerDyn for MediaPlayerOnErrorListener {
    fn as_MediaPlayerOnErrorListener(&self) -> &MediaPlayerOnErrorListener { self }
    fn as_MediaPlayerOnErrorListener_mut(&mut self) -> &mut MediaPlayerOnErrorListener { self }
}


pub struct MediaPlayerOnCompletionListener {
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}

// impl OnCompletionListener for MediaPlayerOnCompletionListener with the methods of the trait

impl MediaPlayerOnCompletionListener {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
        let mut this = Self {
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
        };
        this
    }

    pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn onCompletion(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) {
        }
}
pub trait MediaPlayerOnCompletionListenerDyn: std::any::Any {
    fn as_MediaPlayerOnCompletionListener(&self) -> &MediaPlayerOnCompletionListener;
    fn as_MediaPlayerOnCompletionListener_mut(&mut self) -> &mut MediaPlayerOnCompletionListener;
    fn onCompletion(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) { MediaPlayerOnCompletionListener::onCompletion(self.as_MediaPlayerOnCompletionListener_mut(), mp) }
}
impl MediaPlayerOnCompletionListenerDyn for MediaPlayerOnCompletionListener {
    fn as_MediaPlayerOnCompletionListener(&self) -> &MediaPlayerOnCompletionListener { self }
    fn as_MediaPlayerOnCompletionListener_mut(&mut self) -> &mut MediaPlayerOnCompletionListener { self }
}


pub struct AndroidMediaPlayerOnBufferingUpdateListener {
    pub base: MediaPlayerOnBufferingUpdateListener,
    pub ON_BUFFERING_UPDATE: String,
    pub androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}


impl AndroidMediaPlayerOnBufferingUpdateListener {
        

        pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
            let mut this = Self {
            base: MediaPlayerOnBufferingUpdateListener::new_struct(jouter, jouter_rc.clone()),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            ON_BUFFERING_UPDATE: String::new(),
            androidMediaPlayerWrapperListener: None,
            };
        this.ON_BUFFERING_UPDATE = String::from("onBufferingUpdate()");
            this.androidMediaPlayerWrapperListener = androidMediaPlayerWrapperListener.clone();
            this
        }

        pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), androidMediaPlayerWrapperListener))))
        }
        

        pub fn onBufferingUpdate(&mut self, mut mediaPlayer: Option<Rc<RefCell<MediaPlayer>>>, mut i: i32) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            jcall!(logUtil).putF(jcall!(StringMaker::new()).append(String::from("Update buffer: ")).appendint(i.clone()).append(String::from("%")).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.ON_BUFFERING_UPDATE.clone());
            jcall!(({ let java_field = jcall!(self.androidMediaPlayerWrapperListener).androidMediaPlayerWrapper.clone(); java_field })).update(crate::javax::microedition::media::PlayerListener::PlayerListener_DEVICE_UNAVAILABLE.with(Clone::clone).clone());
        }
}
impl std::ops::Deref for AndroidMediaPlayerOnBufferingUpdateListener {
    type Target = MediaPlayerOnBufferingUpdateListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AndroidMediaPlayerOnBufferingUpdateListener {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnBufferingUpdateListenerDyn for AndroidMediaPlayerOnBufferingUpdateListener {
    fn as_MediaPlayerOnBufferingUpdateListener(&self) -> &crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnBufferingUpdateListener { &self.base }
    fn as_MediaPlayerOnBufferingUpdateListener_mut(&mut self) -> &mut crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnBufferingUpdateListener { &mut self.base }
    fn onBufferingUpdate(&mut self, mut mediaPlayer: Option<Rc<RefCell<MediaPlayer>>>, mut i: i32) { Self::onBufferingUpdate(self, mediaPlayer, i) }
}


pub struct AndroidMediaPlayerOnPreparedListener {
    pub base: MediaPlayerOnPreparedListener,
    pub ON_PREPARE: String,
    pub androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}


impl AndroidMediaPlayerOnPreparedListener {
        

        pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
            let mut this = Self {
            base: MediaPlayerOnPreparedListener::new_struct(jouter, jouter_rc.clone()),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            ON_PREPARE: String::new(),
            androidMediaPlayerWrapperListener: None,
            };
        this.ON_PREPARE = String::from("onPrepare()");
            this.androidMediaPlayerWrapperListener = androidMediaPlayerWrapperListener.clone();
            this
        }

        pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), androidMediaPlayerWrapperListener))))
        }
        

        pub fn onPrepared(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(logUtil).putF(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.ON_PREPARE.clone());
            jcall!(({ let java_field = jcall!(self.androidMediaPlayerWrapperListener).androidMediaPlayerWrapper.clone(); java_field })).update(crate::javax::microedition::media::PlayerListener::PlayerListener_DEVICE_AVAILABLE.with(Clone::clone).clone());
        }
}
impl std::ops::Deref for AndroidMediaPlayerOnPreparedListener {
    type Target = MediaPlayerOnPreparedListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AndroidMediaPlayerOnPreparedListener {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnPreparedListenerDyn for AndroidMediaPlayerOnPreparedListener {
    fn as_MediaPlayerOnPreparedListener(&self) -> &crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnPreparedListener { &self.base }
    fn as_MediaPlayerOnPreparedListener_mut(&mut self) -> &mut crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnPreparedListener { &mut self.base }
    fn onPrepared(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) { Self::onPrepared(self, mp) }
}


pub struct AndroidMediaPlayerOnErrorListener {
    pub base: MediaPlayerOnErrorListener,
    pub ON_ERROR: String,
    pub androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}


impl AndroidMediaPlayerOnErrorListener {
        

        pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
            let mut this = Self {
            base: MediaPlayerOnErrorListener::new_struct(jouter, jouter_rc.clone()),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            ON_ERROR: String::new(),
            androidMediaPlayerWrapperListener: None,
            };
        this.ON_ERROR = String::from("onError()");
            this.androidMediaPlayerWrapperListener = androidMediaPlayerWrapperListener.clone();
            this
        }

        pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), androidMediaPlayerWrapperListener))))
        }
        

        pub fn onError(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>, mut what: i32, mut extra: i32) -> bool {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            jcall!(logUtil).putF(jcall!(StringMaker::new()).append(({ let java_field = jcall!(CommonLabels::getInstance()).START_LABEL.clone(); java_field }).clone()).append(String::from("What: ")).appendint(what.clone()).append(String::from(" Extra: ")).appendint(extra.clone()).toString(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.ON_ERROR.clone());
            jcall!(({ let java_field = jcall!(self.androidMediaPlayerWrapperListener).androidMediaPlayerWrapper.clone(); java_field })).update(crate::javax::microedition::media::PlayerListener::PlayerListener_ERROR.with(Clone::clone).clone());
            return true;
        }
}
impl std::ops::Deref for AndroidMediaPlayerOnErrorListener {
    type Target = MediaPlayerOnErrorListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AndroidMediaPlayerOnErrorListener {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnErrorListenerDyn for AndroidMediaPlayerOnErrorListener {
    fn as_MediaPlayerOnErrorListener(&self) -> &crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnErrorListener { &self.base }
    fn as_MediaPlayerOnErrorListener_mut(&mut self) -> &mut crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnErrorListener { &mut self.base }
    fn onError(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>, mut what: i32, mut extra: i32) -> bool { Self::onError(self, mp, what, extra) }
}


pub struct AndroidMediaPlayerOnCompletionListener {
    pub base: MediaPlayerOnCompletionListener,
    pub ON_COMPLETE: String,
    pub androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
    pub jouter: *mut AndroidMediaPlayerWrapperListener,
    pub jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>,
}


impl AndroidMediaPlayerOnCompletionListener {
        

        pub fn new_struct(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Self {
            let mut this = Self {
            base: MediaPlayerOnCompletionListener::new_struct(jouter, jouter_rc.clone()),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            ON_COMPLETE: String::new(),
            androidMediaPlayerWrapperListener: None,
            };
        this.ON_COMPLETE = String::from("onComplete()");
            this.androidMediaPlayerWrapperListener = androidMediaPlayerWrapperListener.clone();
            this
        }

        pub fn new(jouter: *mut AndroidMediaPlayerWrapperListener, jouter_rc: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>, mut androidMediaPlayerWrapperListener: Option<Rc<RefCell<AndroidMediaPlayerWrapperListener>>>) -> Option<Rc<RefCell<Self>>> {
            Some(Rc::new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone(), androidMediaPlayerWrapperListener))))
        }
        

        pub fn onCompletion(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) {
            let mut logUtil: Option<Rc<RefCell<LogUtil>>> = LogUtil::getInstance();
            let mut commonStrings: Option<Rc<RefCell<CommonStrings>>> = CommonStrings::getInstance();
            jcall!(logUtil).putF(({ let java_field = jcall!(commonStrings).START.clone(); java_field }).clone(), crate::java_into_object(String::from(std::any::type_name::<Self>())), self.ON_COMPLETE.clone());
            jcall!(({ let java_field = jcall!(self.androidMediaPlayerWrapperListener).androidMediaPlayerWrapper.clone(); java_field })).update(crate::javax::microedition::media::PlayerListener::PlayerListener_END_OF_MEDIA.with(Clone::clone).clone());
        }
}
impl std::ops::Deref for AndroidMediaPlayerOnCompletionListener {
    type Target = MediaPlayerOnCompletionListener;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for AndroidMediaPlayerOnCompletionListener {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnCompletionListenerDyn for AndroidMediaPlayerOnCompletionListener {
    fn as_MediaPlayerOnCompletionListener(&self) -> &crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnCompletionListener { &self.base }
    fn as_MediaPlayerOnCompletionListener_mut(&mut self) -> &mut crate::org::allbinary::media::audio::AndroidMediaPlayerWrapperListener::MediaPlayerOnCompletionListener { &mut self.base }
    fn onCompletion(&mut self, mut mp: Option<Rc<RefCell<MediaPlayer>>>) { Self::onCompletion(self, mp) }
}


